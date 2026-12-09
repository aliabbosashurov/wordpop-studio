//! Declarative animation descriptions.
//!
//! Evaluation lives in the `wordpop-animation` crate; this module only defines
//! the data so documents and templates can be serialized independently of the
//! animation engine.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::time::Millis;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Easing {
    Linear,
    EaseIn,
    #[default]
    EaseOut,
    EaseInOut,
    /// Overshoots slightly before settling (good for "pop" entrances).
    BackOut,
    /// Damped spring-like settle.
    ElasticOut,
    BounceOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Direction {
    Left,
    Right,
    #[default]
    Up,
    Down,
}

/// What an animation does. Entrance kinds animate *towards* the element's
/// resting state; exit kinds animate *away* from it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AnimationKind {
    FadeIn,
    FadeOut,
    /// Scale from `from` (e.g. 0.6) to 1.
    ScaleIn { from: f32 },
    /// Scale from 1 to `to`.
    ScaleOut { to: f32 },
    /// Move in from `distance` pixels away in `direction`.
    SlideIn { direction: Direction, distance: f32 },
    SlideOut { direction: Direction, distance: f32 },
    /// Continuous scale change over the animation range (Ken Burns style).
    Zoom { from: f32, to: f32 },
    /// Scale 0 → overshoot → 1 combined with a quick fade.
    Pop,
    /// Wipe the element into view from the given edge.
    Reveal { direction: Direction },
    /// Rotate by `degrees` over the range (relative to resting rotation).
    Rotate { degrees: f32 },
    /// Repeating gentle scale pulse.
    Pulse { amount: f32, period_ms: Millis },
}

impl AnimationKind {
    /// Whether the element is hidden before this animation starts.
    #[must_use]
    pub const fn is_entrance(self) -> bool {
        matches!(self, Self::FadeIn | Self::ScaleIn { .. } | Self::SlideIn { .. } | Self::Pop | Self::Reveal { .. })
    }

    /// Whether the element stays in its end state after this animation.
    #[must_use]
    pub const fn is_exit(self) -> bool {
        matches!(self, Self::FadeOut | Self::ScaleOut { .. } | Self::SlideOut { .. })
    }
}

/// Which element boundary the animation is positioned against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AnimationAnchor {
    /// `delay` counts forward from the element's start.
    #[default]
    Start,
    /// The animation *ends* `delay` ms before the element ends.
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Animation {
    pub kind: AnimationKind,
    pub anchor: AnimationAnchor,
    pub delay_ms: Millis,
    pub duration_ms: Millis,
    pub easing: Easing,
}

impl Animation {
    #[must_use]
    pub const fn entrance(kind: AnimationKind, delay_ms: Millis, duration_ms: Millis, easing: Easing) -> Self {
        Self { kind, anchor: AnimationAnchor::Start, delay_ms, duration_ms, easing }
    }

    #[must_use]
    pub const fn exit(kind: AnimationKind, duration_ms: Millis) -> Self {
        Self { kind, anchor: AnimationAnchor::End, delay_ms: 0, duration_ms, easing: Easing::EaseIn }
    }
}
