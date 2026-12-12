//! Visual elements (layers) placed inside a scene.
//!
//! Z-order is the element's index inside [`crate::Scene::elements`]: the first
//! element is drawn first (bottom-most).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::animation::Animation;
use crate::asset_ref::AssetRef;
use crate::geometry::Vec2;
use crate::paint::{Fill, Shadow, Stroke};
use crate::time::Millis;
use crate::timer::TimerProps;
use crate::typography::{AutoFit, TextBackground, TextStyle};

/// Placement of an element's box on the canvas.
///
/// `x`/`y` is the top-left corner of the *unrotated, unscaled* box. Rotation
/// (degrees, clockwise) and uniform `scale` are applied around the box center.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    pub scale: f32,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Transform {
    #[must_use]
    pub const fn rect(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height, rotation: 0.0, scale: 1.0, flip_x: false, flip_y: false }
    }

    /// Center point of the box.
    #[must_use]
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

/// When an element is on screen, relative to its scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Timing {
    pub start_ms: Millis,
    /// `None` keeps the element visible until the end of the scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub duration_ms: Option<Millis>,
}

impl Timing {
    /// The `[start, end)` window of the element within a scene of `scene_ms`.
    #[must_use]
    pub fn window(&self, scene_ms: Millis) -> (Millis, Millis) {
        let end = self.duration_ms.map_or(scene_ms, |d| self.start_ms.saturating_add(d)).min(scene_ms);
        (self.start_ms.min(end), end)
    }
}

/// How an image is fitted into its element box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Fit {
    /// Whole image visible, letterboxed inside the box.
    Contain,
    /// Box completely covered, overflow cropped.
    #[default]
    Cover,
    /// Image stretched to the box (aspect ratio not preserved).
    Stretch,
}

/// Source crop in normalized image coordinates (`0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImageCrop {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ImageCrop {
    pub const FULL: Self = Self { x: 0.0, y: 0.0, width: 1.0, height: 1.0 };
}

impl Default for ImageCrop {
    fn default() -> Self {
        Self::FULL
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImageProps {
    /// The image to display. `None` marks an empty slot to be filled later
    /// (e.g. a template photo placeholder).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source: Option<AssetRef>,
    /// The untouched original when `source` is a processed derivative
    /// (e.g. background removed). Restoring copies this back into `source`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub original: Option<AssetRef>,
    /// Data field that fills this slot during batch generation (e.g. `image`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub binding: Option<String>,
    pub fit: Fit,
    #[serde(default)]
    pub crop: ImageCrop,
    pub corner_radius: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub border: Option<Stroke>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub shadow: Option<Shadow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TextProps {
    /// Text content. `{{field}}` tokens are replaced with scene data values.
    pub content: String,
    pub style: TextStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub background: Option<TextBackground>,
    #[serde(default)]
    pub auto_fit: AutoFit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ShapeKind {
    #[default]
    Rectangle,
    Ellipse,
    /// Horizontal line through the vertical center of the box (dividers).
    Line,
    /// A filled shape through `ShapeProps::points` (angular planes, waves, starbursts).
    Polygon,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ShapeProps {
    pub shape: ShapeKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fill: Option<Fill>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stroke: Option<Stroke>,
    pub corner_radius: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub shadow: Option<Shadow>,
    /// Corners of a [`ShapeKind::Polygon`], as fractions (0-1) of the element's box, so the shape
    /// scales and re-fits with the box like every other element.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(skip)]
    pub points: Vec<Vec2>,
}

/// Type-specific element content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum ElementKind {
    Image(ImageProps),
    Text(TextProps),
    Shape(ShapeProps),
    Timer(TimerProps),
}

impl ElementKind {
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Image(_) => "Image",
            Self::Text(_) => "Text",
            Self::Shape(_) => "Shape",
            Self::Timer(_) => "Timer",
        }
    }
}

/// A single layer of a scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Element {
    pub id: String,
    pub name: String,
    pub transform: Transform,
    pub opacity: f32,
    pub visible: bool,
    pub locked: bool,
    #[serde(default)]
    pub timing: Timing,
    #[serde(default)]
    pub animations: Vec<Animation>,
    pub content: ElementKind,
}

impl Element {
    /// Creates a visible, unlocked, fully opaque element with a fresh id.
    #[must_use]
    pub fn new(name: impl Into<String>, transform: Transform, content: ElementKind) -> Self {
        Self {
            id: crate::ids::new_id(),
            name: name.into(),
            transform,
            opacity: 1.0,
            visible: true,
            locked: false,
            timing: Timing::default(),
            animations: Vec::new(),
            content,
        }
    }

    #[must_use]
    pub fn with_timing(mut self, start_ms: Millis, duration_ms: Option<Millis>) -> Self {
        self.timing = Timing { start_ms, duration_ms };
        self
    }

    #[must_use]
    pub fn with_animation(mut self, animation: Animation) -> Self {
        self.animations.push(animation);
        self
    }

    /// Convenience constructor for a filled rectangle.
    #[must_use]
    pub fn rectangle(name: impl Into<String>, transform: Transform, fill: Fill, corner_radius: f32) -> Self {
        Self::new(
            name,
            transform,
            ElementKind::Shape(ShapeProps {
                shape: ShapeKind::Rectangle,
                fill: Some(fill),
                stroke: None,
                corner_radius,
                shadow: None,
                points: Vec::new(),
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_window_is_clamped_to_scene() {
        let t = Timing { start_ms: 500, duration_ms: Some(10_000) };
        assert_eq!(t.window(3000), (500, 3000));
        assert_eq!(Timing::default().window(3000), (0, 3000));
        let late = Timing { start_ms: 5000, duration_ms: None };
        assert_eq!(late.window(3000), (3000, 3000));
    }
}
