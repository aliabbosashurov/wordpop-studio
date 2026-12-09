//! The WordPop time model.
//!
//! * The document stores all times as integer **milliseconds** ([`Millis`]).
//!   This keeps projects and templates independent of the output frame rate.
//! * Rendering happens on integer **frame indices**. A [`FrameRate`] is a
//!   rational number (`num / den` frames per second) so NTSC-style rates such
//!   as 30000/1001 are represented exactly.
//! * Conversions are centralized here so scene boundaries are quantized the
//!   same way everywhere (export, preview, audio placement).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Duration or timestamp in whole milliseconds.
pub type Millis = u32;

/// Rational frame rate in frames per second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FrameRate {
    pub num: u32,
    pub den: u32,
}

impl FrameRate {
    pub const FPS_30: Self = Self::integer(30);

    #[must_use]
    pub const fn integer(fps: u32) -> Self {
        Self { num: fps, den: 1 }
    }

    /// Frames per second as a float (for display and easing math only).
    #[must_use]
    pub fn as_f64(self) -> f64 {
        f64::from(self.num) / f64::from(self.den.max(1))
    }

    /// Number of whole frames covering `ms`, rounded to the nearest frame.
    ///
    /// Every subsystem must use this function to quantize durations so that
    /// video, audio and preview agree on where scenes start and end.
    #[must_use]
    pub fn frames_for(self, ms: Millis) -> u32 {
        let numer = u64::from(ms) * u64::from(self.num);
        let denom = 1000 * u64::from(self.den.max(1));
        u32::try_from((numer + denom / 2) / denom).unwrap_or(u32::MAX)
    }

    /// Presentation time of `frame` in (fractional) milliseconds.
    #[must_use]
    pub fn frame_to_ms(self, frame: u32) -> f64 {
        f64::from(frame) * 1000.0 * f64::from(self.den.max(1)) / f64::from(self.num.max(1))
    }

    /// FFmpeg-style rate string, e.g. `30/1`.
    #[must_use]
    pub fn ffmpeg_rate(self) -> String {
        format!("{}/{}", self.num, self.den.max(1))
    }
}

impl Default for FrameRate {
    fn default() -> Self {
        Self::FPS_30
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantizes_durations_to_frames() {
        let fps = FrameRate::FPS_30;
        assert_eq!(fps.frames_for(3000), 90);
        assert_eq!(fps.frames_for(16), 0);
        assert_eq!(fps.frames_for(17), 1);
        assert_eq!(fps.frames_for(1000 / 30 * 2), 2);
    }

    #[test]
    fn handles_ntsc_rates() {
        let ntsc = FrameRate { num: 30000, den: 1001 };
        assert_eq!(ntsc.frames_for(1001), 30);
        assert!((ntsc.frame_to_ms(30) - 1001.0).abs() < 1e-9);
    }
}
