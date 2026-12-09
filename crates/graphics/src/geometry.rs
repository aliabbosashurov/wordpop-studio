//! Path construction helpers.

use std::f32::consts::FRAC_PI_2;

use tiny_skia::{Path, PathBuilder, Point, Rect, Transform};

/// Rounded rectangle; `radius` is clamped to half the shortest side.
pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<Path> {
    let r = radius.clamp(0.0, w.min(h) / 2.0);
    if r <= 0.01 {
        return Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    // Cubic Bézier circle-approximation constant.
    let k = r * 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn ellipse(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    Rect::from_xywh(x, y, w, h).and_then(PathBuilder::from_oval)
}

/// Appends a circular arc to `pb`. Angles are in degrees, 0° = 12 o'clock,
/// positive sweep = clockwise. Starts a new sub-path when `move_first`.
fn push_arc(pb: &mut PathBuilder, cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32, move_first: bool) {
    let to_rad = |deg: f32| deg.to_radians() - FRAC_PI_2;
    let segments = (sweep_deg.abs() / 90.0).ceil().max(1.0) as usize;
    let step = sweep_deg.to_radians() / segments as f32;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let mut a0 = to_rad(start_deg);
    let point = |a: f32| (cx + r * a.cos(), cy + r * a.sin());
    let (sx, sy) = point(a0);
    if move_first {
        pb.move_to(sx, sy);
    } else {
        pb.line_to(sx, sy);
    }
    for _ in 0..segments {
        let a1 = a0 + step;
        let (x0, y0) = point(a0);
        let (x1, y1) = point(a1);
        pb.cubic_to(
            x0 - k * r * a0.sin(),
            y0 + k * r * a0.cos(),
            x1 + k * r * a1.sin(),
            y1 - k * r * a1.cos(),
            x1,
            y1,
        );
        a0 = a1;
    }
}

/// Open arc path (for stroking rings).
pub fn arc(cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32) -> Option<Path> {
    if sweep_deg.abs() < 0.05 || r <= 0.0 {
        return None;
    }
    let mut pb = PathBuilder::new();
    push_arc(&mut pb, cx, cy, r, start_deg, sweep_deg.clamp(-360.0, 360.0), true);
    pb.finish()
}

/// Closed pie-slice path.
pub fn pie(cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32) -> Option<Path> {
    if sweep_deg.abs() < 0.05 || r <= 0.0 {
        return None;
    }
    if sweep_deg.abs() >= 359.95 {
        return ellipse(cx - r, cy - r, r * 2.0, r * 2.0);
    }
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy);
    push_arc(&mut pb, cx, cy, r, start_deg, sweep_deg, false);
    pb.close();
    pb.finish()
}

/// Axis-aligned device-space bounds of `rect` after `ts`.
pub fn device_bounds(rect: Rect, ts: Transform) -> Option<Rect> {
    let mut pts = [
        Point::from_xy(rect.left(), rect.top()),
        Point::from_xy(rect.right(), rect.top()),
        Point::from_xy(rect.right(), rect.bottom()),
        Point::from_xy(rect.left(), rect.bottom()),
    ];
    ts.map_points(&mut pts);
    Rect::from_points(&pts)
}

/// Integer pixel box covering `rect`, clipped to `0..width × 0..height`.
pub fn pixel_box(rect: Rect, width: u32, height: u32) -> Option<(i32, i32, u32, u32)> {
    let x0 = rect.left().floor().max(0.0) as i32;
    let y0 = rect.top().floor().max(0.0) as i32;
    let x1 = (rect.right().ceil() as i32).min(width as i32);
    let y1 = (rect.bottom().ceil() as i32).min(height as i32);
    (x1 > x0 && y1 > y0).then(|| (x0, y0, (x1 - x0) as u32, (y1 - y0) as u32))
}

/// Approximate uniform scale factor of a transform (for blur radii etc.).
pub fn transform_scale(ts: Transform) -> f32 {
    ((ts.sx * ts.sy - ts.kx * ts.ky).abs()).sqrt().max(1e-6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rect_bounds_match_box() {
        let p = rounded_rect(10.0, 20.0, 100.0, 50.0, 12.0).unwrap();
        let b = p.bounds();
        assert!((b.left() - 10.0).abs() < 0.01 && (b.bottom() - 70.0).abs() < 0.01);
    }

    #[test]
    fn full_arc_spans_circle() {
        let p = arc(50.0, 50.0, 40.0, 0.0, 360.0).unwrap();
        let b = p.bounds();
        assert!((b.width() - 80.0).abs() < 0.5 && (b.height() - 80.0).abs() < 0.5);
    }

    #[test]
    fn pixel_box_clips() {
        let r = Rect::from_ltrb(-5.0, -5.0, 10.2, 10.2).unwrap();
        assert_eq!(pixel_box(r, 8, 100), Some((0, 0, 8, 11)));
        assert_eq!(pixel_box(Rect::from_ltrb(200.0, 0.0, 300.0, 1.0).unwrap(), 100, 100), None);
    }
}
