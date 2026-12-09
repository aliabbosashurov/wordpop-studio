//! Conversion of model paints into tiny-skia shaders.

use tiny_skia::{GradientStop as SkStop, LinearGradient, Paint, Point, RadialGradient, Shader, SpreadMode, Transform};
use wordpop_core::{Color, Fill, GradientStop};

pub fn sk_color(c: Color) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

pub fn solid_paint(c: Color) -> Paint<'static> {
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    paint.set_color(sk_color(c));
    paint
}

fn stops(stops: &[GradientStop]) -> Vec<SkStop> {
    let mut sorted: Vec<&GradientStop> = stops.iter().collect();
    sorted.sort_by(|a, b| a.offset.total_cmp(&b.offset));
    sorted.into_iter().map(|s| SkStop::new(s.offset.clamp(0.0, 1.0), sk_color(s.color))).collect()
}

/// Builds a paint for `fill` spanning the box `(x, y, w, h)` in local space.
pub fn fill_paint(fill: &Fill, x: f32, y: f32, w: f32, h: f32) -> Paint<'static> {
    let shader = match fill {
        Fill::Solid { color } => Shader::SolidColor(sk_color(*color)),
        Fill::LinearGradient { angle, stops: s } => {
            let (sin, cos) = angle.to_radians().sin_cos();
            let half = ((w * cos).abs() + (h * sin).abs()) / 2.0;
            let (cx, cy) = (x + w / 2.0, y + h / 2.0);
            LinearGradient::new(
                Point::from_xy(cx - cos * half, cy - sin * half),
                Point::from_xy(cx + cos * half, cy + sin * half),
                stops(s),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap_or_else(|| first_color(s))
        }
        Fill::RadialGradient { stops: s } => {
            let center = Point::from_xy(x + w / 2.0, y + h / 2.0);
            let radius = w.hypot(h) / 2.0;
            RadialGradient::new(center, 0.0, center, radius, stops(s), SpreadMode::Pad, Transform::identity())
                .unwrap_or_else(|| first_color(s))
        }
    };
    Paint { shader, anti_alias: true, ..Paint::default() }
}

fn first_color(stops: &[GradientStop]) -> Shader<'static> {
    Shader::SolidColor(stops.first().map_or(tiny_skia::Color::TRANSPARENT, |s| sk_color(s.color)))
}
