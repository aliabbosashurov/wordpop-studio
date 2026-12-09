//! Countdown timer components.
//!
//! Timers are procedural: the renderer draws them from these parameters at
//! every frame, so they stay crisp at any size and are fully editable.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::asset_ref::AssetRef;
use crate::color::Color;
use crate::paint::Fill;
use crate::time::Millis;
use crate::typography::FontSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TimerPreset {
    /// Thin circle outline with the remaining seconds in the middle.
    MinimalCircle,
    /// Thick ring that depletes clockwise.
    ProgressRing,
    /// Large number that pops on every second.
    BigNumber,
    /// Horizontal bar that shrinks from right to left.
    ProgressBar,
    /// Filled pie slice that sweeps away.
    Radial,
    /// `00:03`-style digital readout.
    Digital,
    /// Ring split into discrete segments that switch off one by one.
    Segmented,
}

impl TimerPreset {
    pub const ALL: [Self; 7] = [
        Self::MinimalCircle,
        Self::ProgressRing,
        Self::BigNumber,
        Self::ProgressBar,
        Self::Radial,
        Self::Digital,
        Self::Segmented,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MinimalCircle => "Minimal Circle",
            Self::ProgressRing => "Progress Ring",
            Self::BigNumber => "Big Number",
            Self::ProgressBar => "Progress Bar",
            Self::Radial => "Radial",
            Self::Digital => "Digital",
            Self::Segmented => "Segmented",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimerStyle {
    /// Color of the remaining-time indicator.
    pub primary: Color,
    /// Color of the elapsed / empty track.
    pub track: Color,
    pub text_color: Color,
    /// Optional disc or panel drawn behind the timer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub background: Option<Fill>,
    /// Stroke thickness in pixels (ring / bar presets).
    pub thickness: f32,
    pub font: FontSpec,
    /// Number size relative to the timer's shortest side.
    pub font_scale: f32,
    pub show_number: bool,
    /// Segment count for [`TimerPreset::Segmented`].
    pub segments: u32,
}

/// Optional sound effects tied to the timer's lifetime.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimerSounds {
    /// Played once at every whole second while counting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tick: Option<AssetRef>,
    /// Played when the countdown reaches zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub finish: Option<AssetRef>,
    pub volume: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimerProps {
    pub preset: TimerPreset,
    /// Length of the countdown. The timer starts at the element's start time.
    pub countdown_ms: Millis,
    pub style: TimerStyle,
    #[serde(default)]
    pub sounds: TimerSounds,
}
