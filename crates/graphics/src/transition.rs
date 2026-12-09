//! Compositing of two scene frames during a transition.

use tiny_skia::{FillRule, FilterQuality, Mask, PathBuilder, Pixmap, PixmapPaint, Rect, Transform};
use wordpop_animation::TransitionFrame;
use wordpop_animation::evaluate::direction_vector;
use wordpop_core::{Direction, TransitionKind};

use crate::paint::solid_paint;

fn draw(target: &mut Pixmap, src: &Pixmap, opacity: f32, ts: Transform) {
    let paint = PixmapPaint { opacity: opacity.clamp(0.0, 1.0), quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
    target.draw_pixmap(0, 0, src.as_ref(), &paint, ts, None);
}

/// Blends `outgoing` and `incoming` (same size) according to `frame`.
/// The result is written into `outgoing`'s buffer and returned.
#[must_use]
pub fn composite(mut outgoing: Pixmap, incoming: &Pixmap, frame: TransitionFrame) -> Pixmap {
    let (w, h) = (outgoing.width() as f32, outgoing.height() as f32);
    let p = frame.progress.clamp(0.0, 1.0);
    match frame.kind {
        TransitionKind::Cut => return incoming.clone(),
        TransitionKind::Crossfade => draw(&mut outgoing, incoming, p, Transform::identity()),
        TransitionKind::Slide { direction } => {
            let (dx, dy) = direction_vector(direction);
            let mut out = Pixmap::new(outgoing.width(), outgoing.height()).unwrap_or_else(|| incoming.clone());
            out.fill(tiny_skia::Color::BLACK);
            draw(&mut out, &outgoing, 1.0, Transform::from_translate(dx * w * p, dy * h * p));
            draw(&mut out, incoming, 1.0, Transform::from_translate(-dx * w * (1.0 - p), -dy * h * (1.0 - p)));
            return out;
        }
        TransitionKind::Wipe { direction } => {
            let rect = match direction {
                Direction::Right => Rect::from_xywh(0.0, 0.0, w * p, h),
                Direction::Left => Rect::from_xywh(w * (1.0 - p), 0.0, w * p, h),
                Direction::Down => Rect::from_xywh(0.0, 0.0, w, h * p),
                Direction::Up => Rect::from_xywh(0.0, h * (1.0 - p), w, h * p),
            };
            if let (Some(rect), Some(mut mask)) = (rect, Mask::new(outgoing.width(), outgoing.height())) {
                mask.fill_path(&PathBuilder::from_rect(rect), FillRule::Winding, true, Transform::identity());
                outgoing.draw_pixmap(0, 0, incoming.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
            }
        }
        TransitionKind::Zoom => {
            let s = 1.0 + 0.15 * (1.0 - p);
            let ts = Transform::from_translate(w / 2.0, h / 2.0).pre_scale(s, s).pre_translate(-w / 2.0, -h / 2.0);
            draw(&mut outgoing, incoming, p, ts);
        }
        TransitionKind::FadeThrough { color } => {
            let (base, alpha) = if p < 0.5 { (None, p * 2.0) } else { (Some(incoming), (1.0 - p) * 2.0) };
            if let Some(inc) = base {
                draw(&mut outgoing, inc, 1.0, Transform::identity());
            }
            let overlay = color.with_alpha((f32::from(color.a) * alpha.clamp(0.0, 1.0)).round() as u8);
            if let Some(r) = Rect::from_xywh(0.0, 0.0, w, h) {
                outgoing.fill_rect(r, &solid_paint(overlay), Transform::identity(), None);
            }
        }
    }
    outgoing
}
