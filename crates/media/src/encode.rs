//! H.264/AAC MP4 encoding from raw RGBA frames piped into FFmpeg.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread::JoinHandle;

use wordpop_core::{FrameRate, VideoEncoder};

use crate::{MediaError, Result, tail};

#[derive(Debug, Clone, PartialEq)]
pub struct EncodeSettings {
    pub width: u32,
    pub height: u32,
    pub fps: FrameRate,
    pub frame_count: u32,
    pub encoder: VideoEncoder,
    pub video_bitrate_kbps: u32,
    pub audio_bitrate_kbps: u32,
    /// Pre-mixed WAV of exactly the video's duration; `None` = silent track.
    pub audio: Option<PathBuf>,
}

impl EncodeSettings {
    fn duration_secs(&self) -> String {
        format!("{:.3}", self.fps.frame_to_ms(self.frame_count) / 1000.0)
    }

    /// FFmpeg arguments writing the MP4 to `output`.
    #[must_use]
    pub fn args(&self, output: &Path) -> Vec<String> {
        let s = |v: &str| v.to_owned();
        let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba"].map(s).to_vec();
        a.extend([s("-s"), format!("{}x{}", self.width, self.height), s("-framerate"), self.fps.ffmpeg_rate(), s("-i"), s("pipe:0")]);
        match &self.audio {
            Some(wav) => a.extend([s("-i"), wav.to_string_lossy().into_owned()]),
            None => a.extend([s("-f"), s("lavfi"), s("-t"), self.duration_secs(), s("-i"), s("anullsrc=r=48000:cl=stereo")]),
        }
        a.extend(["-map", "0:v:0", "-map", "1:a:0"].map(s));
        a.extend([s("-vf"), s("scale=out_color_matrix=bt709:out_range=tv,format=yuv420p")]);
        a.extend(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"].map(s));
        let br = self.video_bitrate_kbps.max(500);
        match self.encoder {
            VideoEncoder::Libx264 => {
                a.extend(["-c:v", "libx264", "-preset", "veryfast", "-threads", "3", "-profile:v", "high"].map(s));
                a.extend([s("-b:v"), format!("{br}k"), s("-maxrate"), format!("{}k", br * 3 / 2), s("-bufsize"), format!("{}k", br * 2)]);
            }
            VideoEncoder::VideoToolbox => {
                a.extend(["-c:v", "h264_videotoolbox", "-profile:v", "high", "-allow_sw", "1"].map(s));
                a.extend([s("-b:v"), format!("{br}k")]);
            }
        }
        a.extend([s("-g"), (self.fps.as_f64() * 2.0).round().to_string()]);
        a.extend([s("-frames:v"), self.frame_count.to_string()]);
        a.extend([s("-c:a"), s("aac"), s("-b:a"), format!("{}k", self.audio_bitrate_kbps.clamp(64, 512)), s("-ar"), s("48000")]);
        a.extend([s("-t"), self.duration_secs(), s("-movflags"), s("+faststart"), s("-f"), s("mp4")]);
        a.push(output.to_string_lossy().into_owned());
        a
    }
}

/// A running FFmpeg encoder that accepts frames.
///
/// Output is written to `<name>.partial.mp4` and only renamed to the final
/// path after FFmpeg exits successfully, so a failed or cancelled export
/// never leaves a truncated file behind.
pub struct FrameSink {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stderr: Option<JoinHandle<String>>,
    frame_bytes: usize,
    frames_written: u32,
    partial: PathBuf,
    output: PathBuf,
}

fn partial_path(output: &Path) -> PathBuf {
    let stem = output.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    output.with_file_name(format!(".{stem}.partial.mp4"))
}

impl FrameSink {
    pub fn start(ffmpeg: &Path, settings: &EncodeSettings, output: &Path) -> Result<Self> {
        let partial = partial_path(output);
        let mut child = Command::new(ffmpeg)
            .args(settings.args(&partial))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|source| MediaError::Spawn { program: "ffmpeg".into(), source })?;
        let stdin = child.stdin.take();
        let mut stderr_pipe = child.stderr.take();
        let stderr = std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(pipe) = stderr_pipe.as_mut() {
                let _ = pipe.read_to_string(&mut text);
            }
            text
        });
        Ok(Self {
            child: Some(child),
            stdin,
            stderr: Some(stderr),
            frame_bytes: settings.width as usize * settings.height as usize * 4,
            frames_written: 0,
            partial,
            output: output.to_path_buf(),
        })
    }

    #[must_use]
    pub const fn frames_written(&self) -> u32 {
        self.frames_written
    }

    fn failure(&mut self) -> MediaError {
        self.stdin = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.wait();
        }
        let message = self.stderr.take().and_then(|h| h.join().ok()).unwrap_or_default();
        let _ = std::fs::remove_file(&self.partial);
        MediaError::Failed { program: "ffmpeg (encoder)".into(), message: tail(&message, 8) }
    }

    /// Writes one RGBA frame (must match the configured size exactly).
    pub fn write_frame(&mut self, rgba: &[u8]) -> Result<()> {
        if rgba.len() != self.frame_bytes {
            return Err(MediaError::Failed {
                program: "encoder".into(),
                message: format!("frame has {} bytes, expected {}", rgba.len(), self.frame_bytes),
            });
        }
        let Some(stdin) = self.stdin.as_mut() else { return Err(self.failure()) };
        if stdin.write_all(rgba).is_err() {
            return Err(self.failure());
        }
        self.frames_written += 1;
        Ok(())
    }

    /// Closes the stream, waits for FFmpeg and moves the file into place.
    pub fn finish(mut self) -> Result<PathBuf> {
        self.stdin = None;
        let status = self.child.take().map(|mut c| c.wait()).transpose()?;
        let message = self.stderr.take().and_then(|h| h.join().ok()).unwrap_or_default();
        if !status.is_some_and(|s| s.success()) {
            let _ = std::fs::remove_file(&self.partial);
            return Err(MediaError::Failed { program: "ffmpeg (encoder)".into(), message: tail(&message, 8) });
        }
        std::fs::rename(&self.partial, &self.output)?;
        Ok(self.output.clone())
    }

    /// Stops FFmpeg and deletes the partial file.
    pub fn abort(mut self) {
        self.kill();
    }

    fn kill(&mut self) {
        self.stdin = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(h) = self.stderr.take() {
            let _ = h.join();
        }
        let _ = std::fs::remove_file(&self.partial);
    }
}

impl Drop for FrameSink {
    fn drop(&mut self) {
        if self.child.is_some() {
            self.kill();
        }
    }
}
