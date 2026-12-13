//! The public rendering entry point.

use std::collections::BTreeSet;
use std::sync::Arc;

use tiny_skia::{Pixmap, Rect, Transform};
use wordpop_animation::{EvalMode, evaluate_element, transition_progress};
use wordpop_core::{AssetResolver, Canvas, Scene};

use crate::draw::{DrawContext, draw_element, paint_image};
use crate::fonts::FontLibrary;
use crate::images::ImageCache;
use crate::paint::fill_paint;
use crate::transition::composite;
use crate::{GraphicsError, Result};

/// Resampling quality trade-off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quality {
    /// Bilinear sampling — interactive preview.
    #[default]
    Draft,
    /// Bicubic sampling — export.
    Final,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderOptions {
    /// Output scale relative to the canvas (1.0 = full resolution).
    pub scale: f32,
    pub mode: EvalMode,
    pub quality: Quality,
    /// Draw hatched placeholders for empty or missing images.
    pub placeholders: bool,
}

impl RenderOptions {
    /// Full-resolution, final-quality options for export.
    #[must_use]
    pub const fn export() -> Self {
        Self { scale: 1.0, mode: EvalMode::Timeline, quality: Quality::Final, placeholders: false }
    }

    /// The same options at a different output scale.
    #[must_use]
    pub const fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Interactive preview options.
    #[must_use]
    pub const fn preview(scale: f32, mode: EvalMode) -> Self {
        Self { scale, mode, quality: Quality::Draft, placeholders: true }
    }
}

/// Non-fatal problems found while rendering.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnostics {
    pub missing_assets: BTreeSet<String>,
    pub missing_fonts: BTreeSet<String>,
}

impl Diagnostics {
    pub fn merge(&mut self, other: Self) {
        self.missing_assets.extend(other.missing_assets);
        self.missing_fonts.extend(other.missing_fonts);
    }

    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.missing_assets.is_empty() && self.missing_fonts.is_empty()
    }
}

/// A rendered, fully opaque RGBA frame.
pub struct Frame {
    pub pixmap: Pixmap,
    pub diagnostics: Diagnostics,
}

impl Frame {
    #[must_use]
    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }

    #[must_use]
    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    /// RGBA bytes. Frames are opaque, so premultiplied equals straight alpha.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        self.pixmap.data()
    }

    /// Baseline JPEG at `quality` (1–100). Frames are opaque, so dropping alpha loses nothing.
    pub fn encode_jpeg(&self, quality: u8) -> Result<Vec<u8>> {
        let rgb: Vec<u8> = self.rgba().as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100))
            .encode(&rgb, self.width(), self.height(), image::ExtendedColorType::Rgb8)
            .map_err(|e| GraphicsError::Encode(e.to_string()))?;
        Ok(out)
    }

    pub fn encode_png(&self) -> Result<Vec<u8>> {
        self.pixmap.encode_png().map_err(|e| GraphicsError::Encode(e.to_string()))
    }
}

/// Stateful renderer holding fonts and decoded-image caches.
///
/// A renderer is not thread-safe; create one per worker thread (export) or
/// guard a shared one with a mutex (preview).
pub struct Renderer {
    fonts: FontLibrary,
    images: ImageCache,
    resolver: Arc<dyn AssetResolver>,
}

impl Renderer {
    #[must_use]
    pub fn new(fonts: FontLibrary, resolver: Arc<dyn AssetResolver>) -> Self {
        Self { fonts, images: ImageCache::new(), resolver }
    }

    pub fn set_resolver(&mut self, resolver: Arc<dyn AssetResolver>) {
        self.resolver = resolver;
    }

    pub fn fonts_mut(&mut self) -> &mut FontLibrary {
        &mut self.fonts
    }

    pub fn clear_image_cache(&mut self) {
        self.images.clear();
    }

    /// Output pixel size for `canvas` at `scale` (always even, at least 2).
    #[must_use]
    pub fn output_size(canvas: &Canvas, scale: f32) -> (u32, u32) {
        let dim = |v: u32| {
            let px = (v as f32 * scale).round() as u32;
            (px + px % 2).max(2)
        };
        (dim(canvas.width), dim(canvas.height))
    }

    fn new_target(canvas: &Canvas, scale: f32) -> Result<Pixmap> {
        let (w, h) = Self::output_size(canvas, scale);
        Pixmap::new(w, h).ok_or(GraphicsError::InvalidSize { width: w, height: h })
    }

    /// Renders `scene` at `scene_ms` (no transition blending).
    pub fn render_scene(&mut self, canvas: &Canvas, scene: &Scene, scene_ms: f64, opts: RenderOptions) -> Result<Frame> {
        let mut pixmap = Self::new_target(canvas, opts.scale)?;
        let mut diagnostics = Diagnostics::default();
        self.paint_scene(&mut pixmap, canvas, scene, scene_ms, opts, &mut diagnostics);
        Ok(Frame { pixmap, diagnostics })
    }

    /// Renders `scene` at `scene_ms`, blending with the final frame of
    /// `previous` while the scene's incoming transition is active.
    pub fn render_frame(&mut self, canvas: &Canvas, previous: Option<&Scene>, scene: &Scene, scene_ms: f64, opts: RenderOptions) -> Result<Frame> {
        let active = previous.and_then(|prev| transition_progress(&scene.transition_in, scene_ms).map(|t| (prev, t)));
        let Some((prev, tf)) = active else {
            return self.render_scene(canvas, scene, scene_ms, opts);
        };
        let mut incoming = self.render_scene(canvas, scene, scene_ms, opts)?;
        let outgoing = self.render_scene(canvas, prev, last_frame_ms(canvas, prev), opts)?;
        incoming.diagnostics.merge(outgoing.diagnostics);
        let pixmap = composite(outgoing.pixmap, &incoming.pixmap, tf);
        Ok(Frame { pixmap, diagnostics: incoming.diagnostics })
    }

    fn paint_scene(&mut self, target: &mut Pixmap, canvas: &Canvas, scene: &Scene, scene_ms: f64, opts: RenderOptions, diagnostics: &mut Diagnostics) {
        let (cw, ch) = (canvas.width as f32, canvas.height as f32);
        // The output size is rounded up to an even number of pixels. Scaling each axis to the exact
        // pixel size (a difference far below one pixel in a thousand) lets the canvas fill the frame;
        // a uniform scale would leave a black row or column along the bottom or right edge.
        let base = Transform::from_scale(target.width() as f32 / cw, target.height() as f32 / ch);
        target.fill(tiny_skia::Color::BLACK);
        if let Some(rect) = Rect::from_xywh(0.0, 0.0, cw, ch) {
            target.fill_rect(rect, &fill_paint(&scene.background.fill, 0.0, 0.0, cw, ch), base, None);
        }
        let mut ctx = DrawContext {
            fonts: &mut self.fonts,
            images: &mut self.images,
            resolver: self.resolver.as_ref(),
            diagnostics,
            quality: opts.quality,
            placeholders: opts.placeholders,
        };
        let mut surface = target.as_mut();
        if let Some(bg) = &scene.background.image {
            match ctx.resolver.resolve(&bg.source).filter(|p| p.is_file()) {
                Some(path) => {
                    paint_image(&mut ctx, &mut surface, &path, bg.fit, wordpop_core::ImageCrop::FULL, cw, ch, 0.0, base, bg.opacity, bg.blur);
                }
                None => {
                    ctx.diagnostics.missing_assets.insert(bg.source.path.clone());
                }
            }
        }
        for el in &scene.elements {
            if let Some(state) = evaluate_element(el, scene.duration_ms, scene_ms, opts.mode) {
                draw_element(&mut ctx, &mut surface, scene, el, &state, base);
            }
        }
    }
}

/// Presentation time of the last frame of `scene`.
#[must_use]
pub fn last_frame_ms(canvas: &Canvas, scene: &Scene) -> f64 {
    let frames = canvas.fps.frames_for(scene.duration_ms).max(1);
    canvas.fps.frame_to_ms(frames - 1)
}
