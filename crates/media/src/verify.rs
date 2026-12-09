//! Post-export verification of the produced MP4.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::FrameRate;

use crate::probe::probe;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Check {
    pub name: String,
    pub expected: String,
    pub actual: String,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VerifyReport {
    pub passed: bool,
    pub checks: Vec<Check>,
}

/// Probes `path` and compares it with the expected output parameters.
pub fn verify_output(ffprobe: &Path, path: &Path, width: u32, height: u32, fps: FrameRate, frames: u32) -> Result<VerifyReport> {
    let info = probe(ffprobe, path)?;
    let expected_ms = fps.frame_to_ms(frames);
    let frame_ms = fps.frame_to_ms(1);
    let mut checks = Vec::new();
    let mut check = |name: &str, expected: String, actual: String, passed: bool| {
        checks.push(Check { name: name.to_owned(), expected, actual, passed });
    };
    let opt = |v: Option<String>| v.unwrap_or_else(|| "missing".to_owned());

    check("Video codec", "h264".into(), opt(info.video_codec.clone()), info.video_codec.as_deref() == Some("h264"));
    check("Audio codec", "aac".into(), opt(info.audio_codec.clone()), info.audio_codec.as_deref() == Some("aac"));
    check(
        "Dimensions",
        format!("{width}×{height}"),
        format!("{}×{}", info.width.unwrap_or(0), info.height.unwrap_or(0)),
        info.width == Some(width) && info.height == Some(height),
    );
    let rate_ok = info.frame_rate.is_some_and(|(n, d)| u64::from(n) * u64::from(fps.den) == u64::from(fps.num) * u64::from(d));
    check("Frame rate", fps.ffmpeg_rate(), info.frame_rate.map_or("missing".into(), |(n, d)| format!("{n}/{d}")), rate_ok);
    if let Some(count) = info.frame_count {
        check("Frame count", frames.to_string(), count.to_string(), count == frames);
    }
    let dur = info.duration_ms.map(f64::from);
    // AAC priming may add up to ~2 audio frames to the container duration.
    let tolerance = frame_ms + 60.0;
    check(
        "Duration",
        format!("{expected_ms:.0} ms"),
        dur.map_or("missing".into(), |d| format!("{d:.0} ms")),
        dur.is_some_and(|d| (d - expected_ms).abs() <= tolerance),
    );
    let audio = info.audio_duration_ms.map(f64::from);
    check(
        "Audio sync",
        format!("{expected_ms:.0} ms ± {tolerance:.0}"),
        audio.map_or("missing".into(), |d| format!("{d:.0} ms")),
        audio.is_some_and(|d| (d - expected_ms).abs() <= tolerance),
    );
    check("Pixel format", "yuv420p".into(), opt(info.pixel_format.clone()), info.pixel_format.as_deref() == Some("yuv420p"));
    let passed = checks.iter().all(|c| c.passed);
    Ok(VerifyReport { passed, checks })
}
