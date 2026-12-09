//! Offline audio mixing into a single WAV track.
//!
//! The filter graph is generated from typed [`MixClip`]s: one decoder input
//! per distinct file (split when a file is used several times), one small
//! chain per clip (trim → gain → fades → delay), then a sum + limiter.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{MediaError, Result, tail};

/// Mixed output sample rate.
pub const SAMPLE_RATE: u32 = 48_000;

/// A fully resolved sound placement. All times in milliseconds.
#[derive(Debug, Clone, PartialEq)]
pub struct MixClip {
    pub path: PathBuf,
    /// Position on the output timeline.
    pub start_ms: f64,
    /// Playback length (already resolved against the source and its container).
    pub duration_ms: f64,
    /// Offset into the source.
    pub trim_start_ms: f64,
    pub volume: f32,
    pub fade_in_ms: f64,
    pub fade_out_ms: f64,
    /// Loop the source to fill `duration_ms`.
    pub looped: bool,
}

fn secs(ms: f64) -> String {
    format!("{:.3}", ms.max(0.0) / 1000.0)
}

/// FFmpeg arguments producing `output` (16-bit stereo WAV of exactly
/// `total_ms`) from `clips`.
#[must_use]
pub fn mix_args(clips: &[MixClip], total_ms: f64, output: &Path) -> Vec<String> {
    let mut args: Vec<String> = ["-hide_banner", "-loglevel", "error", "-y"].map(str::to_owned).to_vec();
    let clips: Vec<&MixClip> = clips.iter().filter(|c| c.duration_ms > 0.5 && c.start_ms < total_ms && c.volume > 0.0).collect();
    // Input 0 is a silent bed of exactly `total_ms`: mixing with
    // `duration=first` makes the output length exact by construction.
    args.extend(["-f", "lavfi", "-t"].map(str::to_owned));
    args.push(secs(total_ms));
    args.extend(["-i".into(), format!("anullsrc=r={SAMPLE_RATE}:cl=stereo")]);
    if !clips.is_empty() {
        // Distinct inputs keyed by (path, looped); input indices start at 1.
        let mut inputs: Vec<(&Path, bool, usize)> = Vec::new();
        let input_of: Vec<usize> = clips
            .iter()
            .map(|c| match inputs.iter().position(|(p, l, _)| *p == c.path && *l == c.looped) {
                Some(i) => {
                    inputs[i].2 += 1;
                    i
                }
                None => {
                    inputs.push((&c.path, c.looped, 1));
                    inputs.len() - 1
                }
            })
            .collect();
        for (path, looped, _) in &inputs {
            if *looped {
                args.extend(["-stream_loop", "-1"].map(str::to_owned));
            }
            args.push("-i".into());
            args.push(path.to_string_lossy().into_owned());
        }
        let mut graph = format!("[0:a]aformat=sample_fmts=fltp:sample_rates={SAMPLE_RATE}:channel_layouts=stereo[bed];");
        for (i, (_, _, uses)) in inputs.iter().enumerate() {
            let _ = write!(graph, "[{}:a]aformat=sample_fmts=fltp:sample_rates={SAMPLE_RATE}:channel_layouts=stereo", i + 1);
            if *uses > 1 {
                let _ = write!(graph, ",asplit={uses}");
            }
            for u in 0..*uses {
                let _ = write!(graph, "[in{i}_{u}]");
            }
            graph.push(';');
        }
        let mut next_use = vec![0usize; inputs.len()];
        for (n, (clip, &input)) in clips.iter().zip(&input_of).enumerate() {
            let u = next_use[input];
            next_use[input] += 1;
            let dur = clip.duration_ms.min(total_ms - clip.start_ms);
            let _ = write!(
                graph,
                "[in{input}_{u}]atrim=start={}:duration={},asetpts=PTS-STARTPTS,volume={:.4}",
                secs(clip.trim_start_ms),
                secs(dur),
                clip.volume
            );
            if clip.fade_in_ms > 0.0 {
                let _ = write!(graph, ",afade=t=in:st=0:d={}", secs(clip.fade_in_ms.min(dur)));
            }
            if clip.fade_out_ms > 0.0 {
                let fo = clip.fade_out_ms.min(dur);
                let _ = write!(graph, ",afade=t=out:st={}:d={}", secs(dur - fo), secs(fo));
            }
            let delay = clip.start_ms.max(0.0).round() as u64;
            let _ = write!(graph, ",adelay={delay}:all=1[c{n}];");
        }
        graph.push_str("[bed]");
        for n in 0..clips.len() {
            let _ = write!(graph, "[c{n}]");
        }
        let _ = write!(
            graph,
            "amix=inputs={}:duration=first:normalize=0:dropout_transition=0,alimiter=limit=0.95:level=disabled,atrim=duration={}[mix]",
            clips.len() + 1,
            secs(total_ms)
        );
        args.extend(["-filter_complex".to_owned(), graph, "-map".to_owned(), "[mix]".to_owned()]);
    }
    args.extend(["-c:a", "pcm_s16le", "-ar"].map(str::to_owned));
    args.push(SAMPLE_RATE.to_string());
    args.extend(["-ac".into(), "2".into(), output.to_string_lossy().into_owned()]);
    args
}

/// Renders the mix to `output` (WAV).
pub fn render_mix(ffmpeg: &Path, clips: &[MixClip], total_ms: f64, output: &Path) -> Result<()> {
    let out = Command::new(ffmpeg)
        .args(mix_args(clips, total_ms, output))
        .output()
        .map_err(|source| MediaError::Spawn { program: "ffmpeg".into(), source })?;
    if out.status.success() {
        Ok(())
    } else {
        Err(MediaError::Failed { program: "ffmpeg (audio mix)".into(), message: tail(&String::from_utf8_lossy(&out.stderr), 8) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(path: &str, start: f64) -> MixClip {
        MixClip { path: path.into(), start_ms: start, duration_ms: 500.0, trim_start_ms: 0.0, volume: 0.8, fade_in_ms: 0.0, fade_out_ms: 100.0, looped: false }
    }

    #[test]
    fn reuses_inputs_with_asplit() {
        let args = mix_args(&[clip("/t.wav", 0.0), clip("/t.wav", 1000.0), clip("/c.wav", 2000.0)], 3000.0, Path::new("/o.wav"));
        assert_eq!(args.iter().filter(|a| *a == "-i").count(), 3, "bed + two files");
        let graph = &args[args.iter().position(|a| a == "-filter_complex").unwrap() + 1];
        assert!(graph.contains("asplit=2"));
        assert!(graph.contains("adelay=1000:all=1"));
        assert!(graph.contains("afade=t=out:st=0.400:d=0.100"));
        assert!(graph.contains("amix=inputs=4:duration=first"));
    }

    #[test]
    fn silence_when_no_clips() {
        let args = mix_args(&[], 1500.0, Path::new("/o.wav"));
        assert!(args.iter().any(|a| a.starts_with("anullsrc")));
        assert!(args.contains(&"1.500".to_owned()));
    }
}
