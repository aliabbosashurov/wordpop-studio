//! Small constructors that keep built-in designs readable.

use wordpop_core::{
    Animation, AnimationKind, AssetRef, AssetScope, AutoFit, Color, Direction, Easing, Element, ElementKind, Fill, Fit,
    FontSpec, ImageCrop, ImageProps, Shadow, ShapeKind, ShapeProps, Stroke, TextAlign, TextBackground, TextCase, TextProps,
    TextStyle, TimerPreset, TimerProps, TimerSounds, TimerStyle, Transform, Vec2, VerticalAlign,
};

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Transform {
    Transform::rect(x, y, w, h)
}

pub fn style(font: &FontSpec, size: f32, color: Color) -> TextStyle {
    TextStyle {
        font: font.clone(),
        size,
        color,
        align: TextAlign::Center,
        vertical_align: VerticalAlign::Middle,
        letter_spacing: 0.0,
        line_height: 1.15,
        case: TextCase::None,
        outline: None,
        shadow: None,
    }
}

pub fn text(name: &str, content: &str, style: TextStyle, t: Transform) -> Element {
    Element::new(
        name,
        t,
        ElementKind::Text(TextProps {
            content: content.to_owned(),
            auto_fit: AutoFit { enabled: true, min_size: (style.size * 0.4).max(14.0) },
            style,
            background: None,
        }),
    )
}

/// Text drawn on a filled, rounded panel.
pub fn panel_text(name: &str, content: &str, style: TextStyle, t: Transform, fill: Fill, radius: f32, padding: f32) -> Element {
    let mut el = text(name, content, style, t);
    if let ElementKind::Text(p) = &mut el.content {
        p.background = Some(TextBackground { fill, padding, corner_radius: radius, stroke: None });
    }
    el
}

pub fn with_panel_stroke(mut el: Element, stroke: Stroke) -> Element {
    if let ElementKind::Text(TextProps { background: Some(bg), .. }) = &mut el.content {
        bg.stroke = Some(stroke);
    }
    el
}

pub fn shape(name: &str, kind: ShapeKind, t: Transform, fill: Option<Fill>, stroke: Option<Stroke>, radius: f32) -> Element {
    Element::new(name, t, ElementKind::Shape(ShapeProps { shape: kind, fill, stroke, corner_radius: radius, shadow: None, points: Vec::new() }))
}

pub fn circle(name: &str, x: f32, y: f32, d: f32, color: Color) -> Element {
    shape(name, ShapeKind::Ellipse, rect(x, y, d, d), Some(Fill::solid(color)), None, 0.0)
}

pub fn card(name: &str, t: Transform, color: Color, radius: f32, shadow: Option<Shadow>) -> Element {
    let mut el = Element::rectangle(name, t, Fill::solid(color), radius);
    if let ElementKind::Shape(s) = &mut el.content {
        s.shadow = shadow;
    }
    el
}

pub fn soft_shadow(color: Color) -> Shadow {
    Shadow { color: color.with_alpha(0x26), offset: Vec2::new(0.0, 18.0), blur: 40.0 }
}

pub fn image_slot(name: &str, t: Transform, radius: f32, border: Option<Stroke>) -> Element {
    Element::new(
        name,
        t,
        ElementKind::Image(ImageProps {
            source: None,
            original: None,
            binding: Some("image".to_owned()),
            fit: Fit::Cover,
            crop: ImageCrop::FULL,
            corner_radius: radius,
            border,
            shadow: None,
        }),
    )
}

pub fn timer_style(primary: Color, track: Color, text: Color, font: &FontSpec) -> TimerStyle {
    TimerStyle {
        primary,
        track,
        text_color: text,
        background: None,
        thickness: 20.0,
        font: font.clone(),
        font_scale: 0.42,
        show_number: true,
        segments: 12,
    }
}

/// Country flag badge (`assets/flags/<code>.png`, square artwork).
pub fn flag(t: Transform, radius: f32, border: Option<Stroke>, code: &str) -> Element {
    Element::new(
        "Flag",
        t,
        ElementKind::Image(ImageProps {
            source: Some(AssetRef::new(AssetScope::Builtin, format!("flags/{code}.png"))),
            original: None,
            binding: None,
            fit: Fit::Cover,
            crop: ImageCrop::FULL,
            corner_radius: radius,
            border,
            shadow: None,
        }),
    )
}

/// Built-in sound reference (files live in the bundled `assets/sounds`).
pub fn builtin_sound(path: &str) -> AssetRef {
    AssetRef::new(AssetScope::Builtin, format!("sounds/{path}"))
}

pub fn timer(name: &str, t: Transform, preset: TimerPreset, countdown_ms: u32, style: TimerStyle) -> Element {
    Element::new(
        name,
        t,
        ElementKind::Timer(TimerProps {
            preset,
            countdown_ms,
            style,
            sounds: TimerSounds {
                tick: Some(builtin_sound("timer/tick.wav")),
                finish: Some(builtin_sound("countdown/time-up.wav")),
                volume: 0.7,
            },
        }),
    )
}

pub fn fade_in(delay: u32, duration: u32) -> Animation {
    Animation::entrance(AnimationKind::FadeIn, delay, duration, Easing::EaseOut)
}

pub fn slide_up(delay: u32, duration: u32, distance: f32) -> Animation {
    Animation::entrance(AnimationKind::SlideIn { direction: Direction::Up, distance }, delay, duration, Easing::EaseOut)
}

pub fn scale_in(delay: u32, duration: u32, from: f32) -> Animation {
    Animation::entrance(AnimationKind::ScaleIn { from }, delay, duration, Easing::BackOut)
}

pub fn pop(delay: u32, duration: u32) -> Animation {
    Animation::entrance(AnimationKind::Pop, delay, duration, Easing::BackOut)
}

pub fn reveal(delay: u32, duration: u32, direction: Direction) -> Animation {
    Animation::entrance(AnimationKind::Reveal { direction }, delay, duration, Easing::EaseInOut)
}

pub fn pulse(amount: f32, period_ms: u32, duration_ms: u32) -> Animation {
    Animation::entrance(AnimationKind::Pulse { amount, period_ms }, 0, duration_ms, Easing::Linear)
}

pub fn upper(mut el: Element) -> Element {
    if let ElementKind::Text(p) = &mut el.content {
        p.style.case = TextCase::Upper;
    }
    el
}

pub fn opacity(mut el: Element, value: f32) -> Element {
    el.opacity = value;
    el
}

pub fn rotated(mut el: Element, degrees: f32) -> Element {
    el.transform.rotation = degrees;
    el
}

/// A filled polygon given in canvas coordinates; the box and the 0-1 points are worked out from them.
pub fn poly(name: &str, pts: &[(f32, f32)], fill: Option<Fill>, stroke: Option<Stroke>) -> Element {
    let (x0, x1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let points = pts.iter().map(|p| Vec2::new((p.0 - x0) / w, (p.1 - y0) / h)).collect();
    Element::new(
        name,
        rect(x0, y0, w, h),
        ElementKind::Shape(ShapeProps { shape: ShapeKind::Polygon, fill, stroke, corner_radius: 0.0, shadow: None, points }),
    )
}

/// A solid polygon.
pub fn poly_solid(name: &str, pts: &[(f32, f32)], color: Color) -> Element {
    poly(name, pts, Some(Fill::solid(color)), None)
}
