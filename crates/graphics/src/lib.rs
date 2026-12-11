//! # wordpop-graphics
//!
//! The single rasterizer used by both the editor preview and video export.
//!
//! * Vector drawing: `tiny-skia` (anti-aliased paths, gradients, patterns).
//! * Typography: `cosmic-text` shaping; glyphs are drawn as **outlines** so
//!   text scales, rotates and strokes exactly the same at every resolution.
//! * Images: decoded with `image`, cached per resolution bucket.
//!
//! Rendering is deterministic: the same composition, time and scale always
//! produce the same pixels.

mod blur;
mod draw;
mod fonts;
mod geometry;
mod images;
mod paint;
mod renderer;
mod text;
mod timer;
mod transition;

pub use fonts::FontLibrary;
pub use images::ImageCache;
pub use renderer::{Diagnostics, Frame, Quality, RenderOptions, Renderer};
pub use text::{GlyphBitmap, TextLayout, layout_text};

/// Errors produced by the rasterizer.
#[derive(Debug, thiserror::Error)]
pub enum GraphicsError {
    #[error("invalid output size {width}×{height}")]
    InvalidSize { width: u32, height: u32 },
    #[error("failed to decode image {path}: {message}")]
    ImageDecode { path: String, message: String },
    #[error("failed to encode image: {0}")]
    Encode(String),
}

pub type Result<T> = std::result::Result<T, GraphicsError>;
