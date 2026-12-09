//! Scene-to-scene transitions.
//!
//! A transition belongs to the *incoming* scene and occupies the first
//! `duration_ms` of it: during that window the outgoing scene's final frame is
//! blended with the incoming scene. Transitions therefore never change the
//! total duration of a video, which keeps scene timing exact.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::animation::{Direction, Easing};
use crate::color::Color;
use crate::time::Millis;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TransitionKind {
    #[default]
    Cut,
    Crossfade,
    /// Incoming scene pushes the outgoing scene out.
    Slide { direction: Direction },
    /// Hard-edged wipe revealing the incoming scene.
    Wipe { direction: Direction },
    /// Incoming scene zooms in while fading.
    Zoom,
    /// Fade to a solid color, then into the incoming scene.
    FadeThrough { color: Color },
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Transition {
    pub kind: TransitionKind,
    pub duration_ms: Millis,
    pub easing: Easing,
}

impl Transition {
    pub const CUT: Self = Self { kind: TransitionKind::Cut, duration_ms: 0, easing: Easing::Linear };

    /// Whether the transition has any visible effect.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.duration_ms > 0 && !matches!(self.kind, TransitionKind::Cut)
    }
}
