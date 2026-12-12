//! Procedural countdown timers.

use tiny_skia::{FillRule, LineCap, PixmapMut, Transform};
use wordpop_core::{AutoFit, Color, Fill, TextAlign, TextCase, TextStyle, TimerPreset, TimerProps, VerticalAlign};

use crate::draw::{DrawContext, sk_stroke};
use crate::geometry::{arc, ellipse, pie, rounded_rect};
use crate::paint::{fill_paint, solid_paint};
use crate::text::layout_text;

/// Countdown progress derived from elapsed time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerReading {
    /// Fraction of time remaining, 1 → 0.
    pub remaining: f32,
    /// Whole seconds shown on the display (ceil of remaining time).
    pub seconds: u32,
    /// Progress through the current second, 0 → 1 (for per-second effects).
    pub second_phase: f32,
}

#[must_use]
pub fn read_timer(countdown_ms: u32, elapsed_ms: f64) -> TimerReading {
    let total = f64::from(countdown_ms.max(1));
    let left = (total - elapsed_ms).clamp(0.0, total);
    let seconds = (left / 1000.0).ceil() as u32;
    let second_phase = if left <= 0.0 { 1.0 } else { (1.0 - (left / 1000.0).fract()) % 1.0 } as f32;
    TimerReading { remaining: (left / total) as f32, seconds, second_phase }
}

fn format_digital(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn draw_number(ctx: &mut DrawContext, target: &mut PixmapMut, timer: &TimerProps, label: &str, (w, h): (f32, f32), size: f32, ts: Transform) {
    let style = TextStyle {
        font: timer.style.font.clone(),
        size,
        color: timer.style.text_color,
        align: TextAlign::Center,
        vertical_align: VerticalAlign::Middle,
        letter_spacing: 0.0,
        line_height: 1.0,
        case: TextCase::None,
        outline: None,
        shadow: None,
    };
    let layout = layout_text(ctx.fonts, label, &style, w, h, AutoFit { enabled: true, min_size: 8.0 });
    if !layout.family_found {
        ctx.diagnostics.missing_fonts.insert(style.font.family.clone());
    }
    if let Some(path) = layout.path {
        target.fill_path(&path, &solid_paint(style.color), FillRule::Winding, ts, None);
    }
}

fn draw_disc_background(target: &mut PixmapMut, fill: Option<&Fill>, cx: f32, cy: f32, r: f32, ts: Transform) {
    if let (Some(fill), Some(path)) = (fill, ellipse(cx - r, cy - r, r * 2.0, r * 2.0)) {
        target.fill_path(&path, &fill_paint(fill, cx - r, cy - r, r * 2.0, r * 2.0), FillRule::Winding, ts, None);
    }
}

/// A circular arc: centre, radius, and start and sweep angles in degrees.
#[derive(Clone, Copy)]
struct ArcSpan {
    cx: f32,
    cy: f32,
    r: f32,
    start: f32,
    sweep: f32,
}

fn stroke_arc(target: &mut PixmapMut, color: Color, span: ArcSpan, width: f32, cap: LineCap, ts: Transform) {
    if let Some(path) = arc(span.cx, span.cy, span.r, span.start, span.sweep) {
        let mut s = sk_stroke(width);
        s.line_cap = cap;
        target.stroke_path(&path, &solid_paint(color), &s, ts, None);
    }
}

/// Draws `timer` into its `w × h` box after `elapsed_ms` of countdown.
pub fn draw_timer(ctx: &mut DrawContext, target: &mut PixmapMut, timer: &TimerProps, w: f32, h: f32, ts: Transform, elapsed_ms: f64) {
    let reading = read_timer(timer.countdown_ms, elapsed_ms);
    let st = &timer.style;
    let (cx, cy) = (w / 2.0, h / 2.0);
    let side = w.min(h);
    let thick = st.thickness.max(1.0);
    let ring_r = (side - thick) / 2.0;
    let number = reading.seconds.to_string();
    let number_size = side * st.font_scale;

    match timer.preset {
        TimerPreset::MinimalCircle | TimerPreset::ProgressRing => {
            draw_disc_background(target, st.background.as_ref(), cx, cy, side / 2.0, ts);
            let cap = if timer.preset == TimerPreset::ProgressRing { LineCap::Round } else { LineCap::Butt };
            let ring = |start: f32, sweep: f32| ArcSpan { cx, cy, r: ring_r, start, sweep };
            stroke_arc(target, st.track, ring(0.0, 360.0), thick, LineCap::Butt, ts);
            // The remaining arc shrinks counter-clockwise towards 12 o'clock.
            stroke_arc(target, st.primary, ring(0.0, 360.0 * reading.remaining), thick, cap, ts);
            if st.show_number {
                draw_number(ctx, target, timer, &number, (w, h), number_size, ts);
            }
        }
        TimerPreset::BigNumber => {
            draw_disc_background(target, st.background.as_ref(), cx, cy, side / 2.0, ts);
            let p = reading.second_phase.clamp(0.0, 1.0);
            let pop = 1.0 + 0.22 * (1.0 - (p * 5.0).min(1.0)).powi(2);
            let local = ts.pre_translate(cx, cy).pre_scale(pop, pop).pre_translate(-cx, -cy);
            draw_number(ctx, target, timer, &number, (w, h), number_size, local);
        }
        TimerPreset::ProgressBar => {
            let radius = h / 2.0;
            if let Some(track) = rounded_rect(0.0, 0.0, w, h, radius) {
                target.fill_path(&track, &solid_paint(st.track), FillRule::Winding, ts, None);
            }
            let fill_w = w * reading.remaining;
            if fill_w > 0.5
                && let Some(bar) = rounded_rect(0.0, 0.0, fill_w.max(h.min(fill_w)), h, radius)
            {
                target.fill_path(&bar, &solid_paint(st.primary), FillRule::Winding, ts, None);
            }
            if st.show_number {
                draw_number(ctx, target, timer, &number, (w, h), h * st.font_scale, ts);
            }
        }
        TimerPreset::Radial => {
            let r = side / 2.0;
            if let Some(disc) = ellipse(cx - r, cy - r, r * 2.0, r * 2.0) {
                target.fill_path(&disc, &solid_paint(st.track), FillRule::Winding, ts, None);
            }
            if let Some(slice) = pie(cx, cy, r, 0.0, 360.0 * reading.remaining) {
                target.fill_path(&slice, &solid_paint(st.primary), FillRule::Winding, ts, None);
            }
            if st.show_number {
                draw_number(ctx, target, timer, &number, (w, h), number_size, ts);
            }
        }
        TimerPreset::Digital => {
            if let (Some(bg), Some(panel)) = (&st.background, rounded_rect(0.0, 0.0, w, h, h * 0.25)) {
                target.fill_path(&panel, &fill_paint(bg, 0.0, 0.0, w, h), FillRule::Winding, ts, None);
            }
            draw_number(ctx, target, timer, &format_digital(reading.seconds), (w * 0.86, h), h * st.font_scale, ts.pre_translate(w * 0.07, 0.0));
        }
        TimerPreset::Segmented => {
            draw_disc_background(target, st.background.as_ref(), cx, cy, side / 2.0, ts);
            let n = st.segments.clamp(2, 60);
            let slot = 360.0 / n as f32;
            let gap = (slot * 0.18).min(8.0);
            let active = (reading.remaining * n as f32).ceil() as u32;
            for i in 0..n {
                let color = if i < active { st.primary } else { st.track };
                stroke_arc(target, color, ArcSpan { cx, cy, r: ring_r, start: i as f32 * slot + gap / 2.0, sweep: slot - gap }, thick, LineCap::Butt, ts);
            }
            if st.show_number {
                draw_number(ctx, target, timer, &number, (w, h), number_size, ts);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_counts_down_whole_seconds() {
        assert_eq!(read_timer(3000, 0.0).seconds, 3);
        assert_eq!(read_timer(3000, 1.0).seconds, 3);
        assert_eq!(read_timer(3000, 1000.0).seconds, 2);
        assert_eq!(read_timer(3000, 2999.0).seconds, 1);
        assert_eq!(read_timer(3000, 3500.0).seconds, 0);
        assert!((read_timer(3000, 1500.0).remaining - 0.5).abs() < 1e-6);
    }

    #[test]
    fn digital_format() {
        assert_eq!(format_digital(3), "00:03");
        assert_eq!(format_digital(75), "01:15");
    }
}
