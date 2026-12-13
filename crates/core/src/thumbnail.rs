//! Thumbnails: the still cover image of a video, designed per template.
//!
//! A template may carry a [`ThumbnailDesign`]: two blueprints (one per video shape) built from the same
//! elements as video scenes, so the thumbnail is drawn by the very same renderer as the video. The design
//! declares where the title goes ([`ThumbnailTitle`]) and how many photos it shows
//! ([`ThumbnailDesign::frames`]). Photos are bound to image elements through the data fields `frame1`,
//! `frame2`, … exactly like a video scene; the title is laid out word by word when the thumbnail is built.
//!
//! Templates without a design simply have no thumbnail yet; the interface marks the ones that do.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::color::Color;
use crate::element::ElementKind;
use crate::paint::Fill;
use crate::project::Canvas;
use crate::scene::Scene;
use crate::template::Template;
use crate::time::FrameRate;
use crate::typography::FontSpec;

/// Size of a horizontal (long video) thumbnail: 1920×1080, the 16:9 YouTube expects.
pub const THUMBNAIL_HORIZONTAL: Canvas = Canvas { width: 1920, height: 1080, fps: FrameRate::FPS_30 };
/// Size of a vertical (Reels, Shorts, TikTok) cover: 1080×1920.
pub const THUMBNAIL_VERTICAL: Canvas = Canvas { width: 1080, height: 1920, fps: FrameRate::FPS_30 };

/// Moment of the blueprint scene that is drawn (everything is at rest by then; a timer shows its first seconds).
pub const THUMBNAIL_AT_MS: f64 = 700.0;

/// Where the title goes on one canvas, in canvas pixels. The text is centred in the box, split into lines
/// and made as large as fits (up to `max_size`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitleBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub max_size: f32,
}

/// A shadow under the title; every distance is a fraction of the letter size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitleShadow {
    pub color: Color,
    pub dx: f32,
    pub dy: f32,
    pub blur: f32,
}

/// The headline. The user types one sentence and marks which of its words stand out; the words are laid
/// out in as many lines (up to `max_lines`) as gives the largest letters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailTitle {
    /// Shown until the user writes their own.
    pub default: String,
    pub font: FontSpec,
    pub color: Color,
    pub highlight_color: Color,
    pub outline_color: Color,
    /// Outline width as a fraction of the letter size (0 = none).
    pub outline: f32,
    pub shadow: Option<TitleShadow>,
    /// Draw the title in capitals.
    pub uppercase: bool,
    /// Extra space between letters, as a fraction of the letter size.
    pub letter_spacing: f32,
    pub max_lines: u32,
    pub horizontal: TitleBox,
    pub vertical: TitleBox,
}

/// The look of the video a thumbnail design was made to go with. When the user changes one of these on the
/// video (the heading font, the title colour, the accent colour of the timer, the background), the thumbnail
/// can follow: whatever differs from this baseline is applied to the thumbnail.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailLink {
    pub font_family: String,
    pub title_color: Color,
    pub accent: Color,
    pub background: Fill,
}

impl ThumbnailLink {
    /// The current look of a template's video, or `None` if it has no title or timer to read it from.
    #[must_use]
    pub fn of(template: &Template) -> Option<Self> {
        let first = template.item.first()?;
        let title = template.item.iter().flat_map(|s| &s.elements).find_map(|e| match &e.content {
            ElementKind::Text(t) if e.name == "Title" => Some(t),
            _ => None,
        })?;
        let timer = template.item.iter().flat_map(|s| &s.elements).find_map(|e| match &e.content {
            ElementKind::Timer(t) => Some(t),
            _ => None,
        })?;
        Some(Self { font_family: title.style.font.family.clone(), title_color: title.style.color, accent: timer.style.primary, background: first.background.fill.clone() })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailDesign {
    /// The video look this design matches; see [`ThumbnailLink`]. Set once the template is complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub link: Option<ThumbnailLink>,
    pub title: ThumbnailTitle,
    /// How many photos the design shows (`frame1` … `frameN` image bindings).
    pub frames: u32,
    /// Layout for long videos, on a [`THUMBNAIL_HORIZONTAL`] canvas.
    pub horizontal: Scene,
    /// Layout for Reels / Shorts, on a [`THUMBNAIL_VERTICAL`] canvas.
    pub vertical: Scene,
}

impl ThumbnailDesign {
    /// The blueprint and canvas for a video shape.
    #[must_use]
    pub fn layout(&self, vertical: bool) -> (Canvas, &Scene) {
        if vertical { (THUMBNAIL_VERTICAL, &self.vertical) } else { (THUMBNAIL_HORIZONTAL, &self.horizontal) }
    }
}
