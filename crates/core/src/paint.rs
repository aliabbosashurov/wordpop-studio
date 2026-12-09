//! Paint primitives: fills, strokes and shadows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::color::Color;
use crate::geometry::Vec2;

/// One color stop of a gradient. `offset` is in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GradientStop {
    pub offset: f32,
    pub color: Color,
}

/// How an area is painted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Fill {
    Solid { color: Color },
    /// Linear gradient across the painted box. `angle` is in degrees,
    /// 0 = left→right, 90 = top→bottom.
    LinearGradient { angle: f32, stops: Vec<GradientStop> },
    /// Radial gradient centered in the painted box.
    RadialGradient { stops: Vec<GradientStop> },
}

impl Fill {
    #[must_use]
    pub const fn solid(color: Color) -> Self {
        Self::Solid { color }
    }
}

/// An outline drawn along a shape or glyph contour.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Stroke {
    pub color: Color,
    pub width: f32,
}

/// A blurred drop shadow.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Shadow {
    pub color: Color,
    pub offset: Vec2,
    /// Blur radius in canvas pixels.
    pub blur: f32,
}
