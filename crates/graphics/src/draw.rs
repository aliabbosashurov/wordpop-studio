//! Drawing of individual elements into a pixmap.

use tiny_skia::{
    FillRule, FilterQuality, LineCap, LineJoin, Mask, Paint, Path, Pattern, Pixmap, PixmapMut, PixmapPaint, Rect,
    SpreadMode, Stroke as SkStroke, Transform,
};
use wordpop_animation::{ElementState, Reveal};
use wordpop_core::{
    AssetResolver, Direction, Element, ElementKind, Fill, Fit, ImageProps, Scene, Shadow, ShapeKind, ShapeProps,
    Stroke, TextProps,
};

use crate::blur::blur;
use crate::fonts::FontLibrary;
use crate::geometry::{device_bounds, ellipse, pixel_box, rounded_rect, transform_scale};
use crate::images::ImageCache;
use crate::paint::{fill_paint, solid_paint};
use crate::renderer::{Diagnostics, Quality};
use crate::text::layout_text;
use crate::timer::draw_timer;

/// Everything element drawing needs besides the target pixmap.
pub struct DrawContext<'a> {
    pub fonts: &'a mut FontLibrary,
    pub images: &'a mut ImageCache,
    pub resolver: &'a dyn AssetResolver,
    pub diagnostics: &'a mut Diagnostics,
    pub quality: Quality,
    pub placeholders: bool,
}

impl DrawContext<'_> {
    pub fn filter(&self) -> FilterQuality {
        match self.quality {
            Quality::Draft => FilterQuality::Bilinear,
            Quality::Final => FilterQuality::Bicubic,
        }
    }
}

pub fn sk_stroke(width: f32) -> SkStroke {
    SkStroke { width: width.max(0.0), line_cap: LineCap::Round, line_join: LineJoin::Round, ..SkStroke::default() }
}

/// Draws a blurred shadow of `path` (local coords, mapped by `ts`).
pub fn draw_shadow(target: &mut PixmapMut, path: &Path, ts: Transform, shadow: &Shadow, base_scale: f32, stroke_pad: f32) {
    if shadow.color.a == 0 {
        return;
    }
    let blur_px = shadow.blur * transform_scale(ts);
    let pad = blur_px * 1.5 + stroke_pad * transform_scale(ts) + 2.0;
    let (dx, dy) = (shadow.offset.x * base_scale, shadow.offset.y * base_scale);
    let Some(bounds) = device_bounds(path.bounds(), ts) else { return };
    let Some(expanded) = Rect::from_ltrb(bounds.left() - pad + dx, bounds.top() - pad + dy, bounds.right() + pad + dx, bounds.bottom() + pad + dy)
    else {
        return;
    };
    let Some((bx, by, bw, bh)) = pixel_box(expanded, target.width(), target.height()) else { return };
    let Some(mut layer) = Pixmap::new(bw, bh) else { return };
    let layer_ts = Transform::from_translate(dx - bx as f32, dy - by as f32).pre_concat(ts);
    layer.fill_path(path, &solid_paint(shadow.color), FillRule::Winding, layer_ts, None);
    if stroke_pad > 0.0 {
        layer.stroke_path(path, &solid_paint(shadow.color), &sk_stroke(stroke_pad * 2.0), layer_ts, None);
    }
    blur(&mut layer, blur_px);
    target.draw_pixmap(bx, by, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}

/// Full local→device transform of an element in its animated state.
pub fn element_transform(el: &Element, state: &ElementState, base: Transform) -> Transform {
    let t = &el.transform;
    let s = t.scale * state.scale;
    let (cx, cy) = t.center();
    let sx = if t.flip_x { -s } else { s };
    let sy = if t.flip_y { -s } else { s };
    base.pre_concat(
        Transform::from_translate(cx + state.offset_x, cy + state.offset_y)
            .pre_rotate(t.rotation + state.rotation)
            .pre_scale(sx, sy)
            .pre_translate(-t.width / 2.0, -t.height / 2.0),
    )
}

/// Extra margin (local px) an element may paint outside its box.
fn overdraw(el: &Element) -> f32 {
    let shadow_pad = |s: &Option<Shadow>| s.map_or(0.0, |s| s.blur * 1.5 + s.offset.x.abs().max(s.offset.y.abs()));
    let stroke_pad = |s: &Option<Stroke>| s.map_or(0.0, |s| s.width);
    match &el.content {
        ElementKind::Image(p) => shadow_pad(&p.shadow) + stroke_pad(&p.border),
        ElementKind::Shape(p) => shadow_pad(&p.shadow) + stroke_pad(&p.stroke),
        ElementKind::Text(p) => {
            shadow_pad(&p.style.shadow) + stroke_pad(&p.style.outline) + p.style.size * 0.5
        }
        ElementKind::Timer(p) => p.style.thickness + p.style.font_scale * el.transform.height.min(el.transform.width),
    }
}

/// Draws one element (with its animated state) onto `target`.
pub fn draw_element(ctx: &mut DrawContext, target: &mut PixmapMut, scene: &Scene, el: &Element, state: &ElementState, base: Transform) {
    let opacity = (el.opacity * state.opacity).clamp(0.0, 1.0);
    if opacity <= 0.001 || state.is_invisible() {
        return;
    }
    let ts = element_transform(el, state, base);
    let needs_layer = opacity < 0.999 || state.reveal.is_some();
    if !needs_layer {
        draw_content(ctx, target, scene, el, state, ts, transform_scale(base));
        return;
    }

    let pad = overdraw(el);
    let local = Rect::from_xywh(-pad, -pad, el.transform.width + pad * 2.0, el.transform.height + pad * 2.0);
    let Some(bounds) = local.and_then(|r| device_bounds(r, ts)) else { return };
    let Some((bx, by, bw, bh)) = pixel_box(bounds, target.width(), target.height()) else { return };
    let Some(mut layer) = Pixmap::new(bw, bh) else { return };
    let layer_ts = Transform::from_translate(-(bx as f32), -(by as f32)).pre_concat(ts);
    draw_content(ctx, &mut layer.as_mut(), scene, el, state, layer_ts, transform_scale(base));
    if let Some(reveal) = state.reveal
        && let Some(mask) = reveal_mask(reveal, el, bw, bh, layer_ts, pad)
    {
        layer.apply_mask(&mask);
    }
    let paint = PixmapPaint { opacity, quality: FilterQuality::Nearest, ..PixmapPaint::default() };
    target.draw_pixmap(bx, by, layer.as_ref(), &paint, Transform::identity(), None);
}

fn reveal_mask(reveal: Reveal, el: &Element, w: u32, h: u32, ts: Transform, pad: f32) -> Option<Mask> {
    let (ew, eh) = (el.transform.width, el.transform.height);
    let p = reveal.progress.clamp(0.0, 1.0);
    let (fw, fh) = (ew + pad * 2.0, eh + pad * 2.0);
    let rect = match reveal.direction {
        // Wipe moving rightwards reveals from the left edge, etc.
        Direction::Right => Rect::from_xywh(-pad, -pad, fw * p, fh),
        Direction::Left => Rect::from_xywh(-pad + fw * (1.0 - p), -pad, fw * p, fh),
        Direction::Down => Rect::from_xywh(-pad, -pad, fw, fh * p),
        Direction::Up => Rect::from_xywh(-pad, -pad + fh * (1.0 - p), fw, fh * p),
    }?;
    let mut mask = Mask::new(w, h)?;
    mask.fill_path(&tiny_skia::PathBuilder::from_rect(rect), FillRule::Winding, true, ts);
    Some(mask)
}

fn draw_content(ctx: &mut DrawContext, target: &mut PixmapMut, scene: &Scene, el: &Element, state: &ElementState, ts: Transform, base_scale: f32) {
    let (w, h) = (el.transform.width, el.transform.height);
    match &el.content {
        ElementKind::Shape(shape) => draw_shape(target, shape, w, h, ts, base_scale),
        ElementKind::Text(text) => draw_text(ctx, target, scene, text, w, h, ts, base_scale),
        ElementKind::Image(img) => draw_image(ctx, target, scene, img, w, h, ts, base_scale),
        ElementKind::Timer(timer) => draw_timer(ctx, target, timer, w, h, ts, state.local_ms),
    }
}

pub fn shape_path(kind: ShapeKind, w: f32, h: f32, radius: f32) -> Option<Path> {
    match kind {
        ShapeKind::Rectangle => rounded_rect(0.0, 0.0, w, h, radius),
        ShapeKind::Ellipse => ellipse(0.0, 0.0, w, h),
        ShapeKind::Line => {
            let mut pb = tiny_skia::PathBuilder::new();
            pb.move_to(0.0, h / 2.0);
            pb.line_to(w, h / 2.0);
            pb.finish()
        }
        // Needs its points: see `polygon_path`.
        ShapeKind::Polygon => None,
    }
}

/// The outline through `points` (fractions of the box), closed.
fn polygon_path(points: &[wordpop_core::Vec2], w: f32, h: f32) -> Option<Path> {
    let (first, rest) = points.split_first()?;
    if rest.len() < 2 {
        return None;
    }
    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(first.x * w, first.y * h);
    for p in rest {
        pb.line_to(p.x * w, p.y * h);
    }
    pb.close();
    pb.finish()
}

fn draw_shape(target: &mut PixmapMut, shape: &ShapeProps, w: f32, h: f32, ts: Transform, base_scale: f32) {
    let path = if shape.shape == ShapeKind::Polygon { polygon_path(&shape.points, w, h) } else { shape_path(shape.shape, w, h, shape.corner_radius) };
    let Some(path) = path else { return };
    let is_line = shape.shape == ShapeKind::Line;
    if let Some(shadow) = &shape.shadow {
        let pad = if is_line { shape.stroke.map_or(h / 2.0, |s| s.width / 2.0) } else { 0.0 };
        draw_shadow(target, &path, ts, shadow, base_scale, pad);
    }
    if is_line {
        // Lines are stroked with the fill color and the box height as width
        // unless an explicit stroke is configured.
        let (paint, width) = match (&shape.stroke, &shape.fill) {
            (Some(s), _) => (solid_paint(s.color), s.width),
            (None, Some(fill)) => (fill_paint(fill, 0.0, 0.0, w, h), h),
            (None, None) => return,
        };
        target.stroke_path(&path, &paint, &sk_stroke(width), ts, None);
        return;
    }
    if let Some(fill) = &shape.fill {
        target.fill_path(&path, &fill_paint(fill, 0.0, 0.0, w, h), FillRule::Winding, ts, None);
    }
    if let Some(stroke) = &shape.stroke
        && stroke.width > 0.0
    {
        let mut s = sk_stroke(stroke.width);
        s.line_cap = LineCap::Butt;
        s.line_join = LineJoin::Miter;
        target.stroke_path(&path, &solid_paint(stroke.color), &s, ts, None);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text(ctx: &mut DrawContext, target: &mut PixmapMut, scene: &Scene, text: &TextProps, w: f32, h: f32, ts: Transform, base_scale: f32) {
    let padding = text.background.as_ref().map_or(0.0, |b| b.padding);
    if let Some(bg) = &text.background
        && let Some(panel) = rounded_rect(0.0, 0.0, w, h, bg.corner_radius)
    {
        target.fill_path(&panel, &fill_paint(&bg.fill, 0.0, 0.0, w, h), FillRule::Winding, ts, None);
        if let Some(stroke) = &bg.stroke {
            target.stroke_path(&panel, &solid_paint(stroke.color), &sk_stroke(stroke.width), ts, None);
        }
    }
    let content = text.style.case.apply(&scene.substitute(&text.content));
    if content.trim().is_empty() {
        return;
    }
    let (aw, ah) = ((w - padding * 2.0).max(1.0), (h - padding * 2.0).max(1.0));
    let layout = layout_text(ctx.fonts, &content, &text.style, aw, ah, text.auto_fit);
    if !layout.family_found {
        ctx.diagnostics.missing_fonts.insert(text.style.font.family.clone());
    }
    let ts = ts.pre_translate(padding, padding);
    let Some(path) = layout.path else {
        draw_bitmaps(target, &layout.bitmaps, ts);
        return;
    };
    if let Some(shadow) = &text.style.shadow {
        let pad = text.style.outline.map_or(0.0, |o| o.width);
        draw_shadow(target, &path, ts, shadow, base_scale, pad);
    }
    if let Some(outline) = &text.style.outline
        && outline.width > 0.0
    {
        target.stroke_path(&path, &solid_paint(outline.color), &sk_stroke(outline.width * 2.0), ts, None);
    }
    target.fill_path(&path, &solid_paint(text.style.color), FillRule::Winding, ts, None);
    draw_bitmaps(target, &layout.bitmaps, ts);
}

/// Draws color glyphs (emoji) of a text layout.
fn draw_bitmaps(target: &mut PixmapMut, bitmaps: &[crate::text::GlyphBitmap], ts: Transform) {
    let paint = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..tiny_skia::PixmapPaint::default() };
    for b in bitmaps {
        target.draw_pixmap(0, 0, b.pixmap.as_ref(), &paint, ts.pre_translate(b.x.round(), b.y.round()), None);
    }
}

/// Destination rect (local coords) and source scale for fitting an image.
fn fit_rect(fit: Fit, box_w: f32, box_h: f32, src_w: f32, src_h: f32) -> (Rect, f32, f32) {
    let (sx, sy) = match fit {
        Fit::Stretch => (box_w / src_w, box_h / src_h),
        Fit::Contain => {
            let s = (box_w / src_w).min(box_h / src_h);
            (s, s)
        }
        Fit::Cover => {
            let s = (box_w / src_w).max(box_h / src_h);
            (s, s)
        }
    };
    let (dw, dh) = (src_w * sx, src_h * sy);
    let rect = Rect::from_xywh((box_w - dw) / 2.0, (box_h - dh) / 2.0, dw, dh).unwrap_or_else(|| Rect::from_xywh(0.0, 0.0, 1.0, 1.0).expect("unit rect"));
    (rect, sx, sy)
}

/// Fills `clip` with the image `path` fitted into a `w × h` box.
#[allow(clippy::too_many_arguments)]
pub fn paint_image(
    ctx: &mut DrawContext,
    target: &mut PixmapMut,
    path: &std::path::Path,
    fit: Fit,
    crop: wordpop_core::ImageCrop,
    w: f32,
    h: f32,
    corner_radius: f32,
    ts: Transform,
    opacity: f32,
    blur_radius: f32,
) -> Option<Path> {
    let needed = w.max(h) * transform_scale(ts) * 1.2;
    // First pass at a cheap bucket only to learn the original dimensions.
    let image = match ctx.images.get(path, needed, blur_radius) {
        Ok(img) => img,
        Err(message) => {
            ctx.diagnostics.missing_assets.insert(format!("{} ({message})", path.display()));
            return None;
        }
    };
    let (ow, oh) = (image.original_width as f32, image.original_height as f32);
    let crop_w = (crop.width.clamp(0.01, 1.0) * ow).max(1.0);
    let crop_h = (crop.height.clamp(0.01, 1.0) * oh).max(1.0);
    let (crop_x, crop_y) = (crop.x.clamp(0.0, 1.0) * ow, crop.y.clamp(0.0, 1.0) * oh);
    let (dest, sx, sy) = fit_rect(fit, w, h, crop_w, crop_h);
    let k = image.pixmap.width() as f32 / ow;
    let clip_rect = match fit {
        Fit::Cover => Rect::from_xywh(0.0, 0.0, w, h)?,
        Fit::Contain | Fit::Stretch => dest,
    };
    let clip = rounded_rect(clip_rect.x(), clip_rect.y(), clip_rect.width(), clip_rect.height(), corner_radius)?;
    let pattern_ts = Transform::from_translate(dest.x() - crop_x * sx, dest.y() - crop_y * sy).pre_scale(sx / k, sy / k);
    let shader = Pattern::new(image.pixmap.as_ref(), SpreadMode::Pad, ctx.filter(), opacity, pattern_ts);
    let paint = Paint { shader, anti_alias: true, ..Paint::default() };
    target.fill_path(&clip, &paint, FillRule::Winding, ts, None);
    Some(clip)
}

#[allow(clippy::too_many_arguments)]
fn draw_image(ctx: &mut DrawContext, target: &mut PixmapMut, scene: &Scene, img: &ImageProps, w: f32, h: f32, ts: Transform, base_scale: f32) {
    let bound = img.binding.as_ref().and_then(|field| scene.data.get(field)).filter(|v| !v.is_empty());
    let source = match (&img.source, bound) {
        (Some(src), _) => Some(src.clone()),
        (None, Some(path)) => Some(wordpop_core::AssetRef::project(path.clone())),
        (None, None) => None,
    };
    let resolved = source.as_ref().and_then(|s| ctx.resolver.resolve(s));
    let Some(file) = resolved.filter(|p| p.is_file()) else {
        if let Some(src) = &source {
            ctx.diagnostics.missing_assets.insert(src.path.clone());
        }
        if ctx.placeholders {
            draw_placeholder(target, w, h, img.corner_radius, ts);
        }
        return;
    };
    if let Some(shadow) = &img.shadow
        && let Some(clip) = rounded_rect(0.0, 0.0, w, h, img.corner_radius)
    {
        draw_shadow(target, &clip, ts, shadow, base_scale, 0.0);
    }
    let clip = paint_image(ctx, target, &file, img.fit, img.crop, w, h, img.corner_radius, ts, 1.0, 0.0);
    if let (Some(border), Some(clip)) = (&img.border, clip)
        && border.width > 0.0
    {
        target.stroke_path(&clip, &solid_paint(border.color), &sk_stroke(border.width), ts, None);
    }
}

/// Neutral hatched box shown in the editor where an image is missing.
fn draw_placeholder(target: &mut PixmapMut, w: f32, h: f32, radius: f32, ts: Transform) {
    let Some(path) = rounded_rect(0.0, 0.0, w, h, radius) else { return };
    let base = wordpop_core::Color::rgba(0x8A, 0x94, 0xA6, 0x40);
    target.fill_path(&path, &fill_paint(&Fill::solid(base), 0.0, 0.0, w, h), FillRule::Winding, ts, None);
    let mut pb = tiny_skia::PathBuilder::new();
    let step = 48.0;
    let mut x = -h;
    while x < w {
        pb.move_to(x, h);
        pb.line_to(x + h, 0.0);
        x += step;
    }
    if let Some(hatch) = pb.finish() {
        let mut mask = Mask::new(target.width(), target.height());
        if let Some(m) = mask.as_mut() {
            m.fill_path(&path, FillRule::Winding, true, ts);
        }
        target.stroke_path(&hatch, &solid_paint(base.with_alpha(0x50)), &sk_stroke(3.0), ts, mask.as_ref());
    }
    let mut dash = sk_stroke(4.0);
    dash.dash = tiny_skia::StrokeDash::new(vec![18.0, 12.0], 0.0);
    target.stroke_path(&path, &solid_paint(base.with_alpha(0xB0)), &dash, ts, None);
}
