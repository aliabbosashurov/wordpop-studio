//! Text styling.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::color::Color;
use crate::paint::{Fill, Shadow, Stroke};

/// Font selection by family name, weight and style.
///
/// Families are resolved against the font library at render time. When a
/// family cannot be found the renderer falls back to a sans-serif face and
/// reports a missing-font warning instead of failing.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FontSpec {
    pub family: String,
    /// CSS-style weight, 100–900.
    pub weight: u16,
    pub italic: bool,
}

impl FontSpec {
    #[must_use]
    pub fn new(family: impl Into<String>, weight: u16) -> Self {
        Self { family: family.into(), weight, italic: false }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VerticalAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// Case transformation applied at render time (the stored text is untouched).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TextCase {
    #[default]
    None,
    Upper,
    Lower,
}

impl TextCase {
    #[must_use]
    pub fn apply(self, text: &str) -> String {
        match self {
            Self::None => text.to_owned(),
            Self::Upper => text.to_uppercase(),
            Self::Lower => text.to_lowercase(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TextStyle {
    pub font: FontSpec,
    /// Font size in canvas pixels.
    pub size: f32,
    pub color: Color,
    pub align: TextAlign,
    pub vertical_align: VerticalAlign,
    /// Additional spacing between characters in pixels.
    pub letter_spacing: f32,
    /// Line height as a multiple of the font size.
    pub line_height: f32,
    pub case: TextCase,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub outline: Option<Stroke>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub shadow: Option<Shadow>,
}

/// A filled panel drawn behind text, sized to the element box.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TextBackground {
    pub fill: Fill,
    pub padding: f32,
    pub corner_radius: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stroke: Option<Stroke>,
}

/// Automatic font-size reduction so that text never overflows its box.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AutoFit {
    pub enabled: bool,
    /// Smallest size the fitter may shrink to, in pixels.
    pub min_size: f32,
}

impl Default for AutoFit {
    fn default() -> Self {
        Self { enabled: true, min_size: 18.0 }
    }
}
