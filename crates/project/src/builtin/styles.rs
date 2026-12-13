//! A builder and drawing helpers shared by the art-style designs (Cubism, Dada, Futurism, Pop Art,
//! Ukiyo-e, Anime, Isometric and Claymation).
//!
//! A design supplies its look as ready-made elements plus two drawing closures (the surrounding world and
//! the frame around the photo); [`build`] puts them on the common quiz structure: question, answer, closing.

use wordpop_core::{
    Background, Canvas, Color, Direction, Element, Fill, ShapeKind, Scene, Shadow, Stroke, TEMPLATE_FORMAT_VERSION,
    Template, Theme, Vec2,
};

use super::common::*;
use super::kit::*;

/// Which screen a world is drawn for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    Question,
    Answer,
    Closing,
}

pub(super) struct Art {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub bg: Background,
    pub theme: Theme,
    /// The surroundings, drawn first on every screen.
    pub world: Box<dyn Fn(&mut Scene, Stage)>,
    /// The frame around the photo: `false` behind the photo, `true` over it.
    pub frame: Box<dyn Fn(&mut Scene, bool)>,
    pub label: Option<Element>,
    pub title: Element,
    pub photo: Element,
    pub timer: Element,
    pub word: Element,
    pub underline: Option<Element>,
    pub pron: Element,
    pub headline: Element,
    pub cta: Element,
}

pub(super) fn build(a: Art) -> Template {
    let grow = scale_in(0, 350, 0.94);
    let mut question = Scene::new("Question", QUESTION_MS, a.bg.clone());
    (a.world)(&mut question, Stage::Question);
    let from = question.elements.len();
    (a.frame)(&mut question, false);
    for el in &mut question.elements[from..] {
        if el.name == "Photo card" {
            el.animations.push(grow);
        }
    }
    question.elements.push(a.photo.with_animation(grow));
    (a.frame)(&mut question, true);
    if let Some(label) = a.label {
        question.elements.push(label.with_animation(fade_in(0, 250)));
    }
    question.elements.push(a.title.with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(a.timer.with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, a.bg.clone());
    answer.audio.push(reveal_sound());
    answer.elements.push(a.word.with_animation(pop(0, 350)));
    if let Some(u) = a.underline {
        answer.elements.push(u.with_animation(reveal(150, 300, Direction::Right)));
    }
    answer.elements.push(a.pron.with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, a.bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    (a.world)(&mut outro, Stage::Closing);
    outro.elements.push(a.headline.with_animation(pop(100, 450)));
    outro.elements.push(a.cta.with_animation(slide_up(350, 400, 50.0)));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: a.id.to_owned(),
        name: a.name.to_owned(),
        description: a.description.to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: a.theme,
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
        thumbnail: None,
    }
}

// ─── Standard places ────────────────────────────────────────────────────────

pub(super) fn photo_box() -> wordpop_core::Transform {
    rect(180.0, 510.0, 720.0, 720.0)
}
pub(super) fn title_box() -> wordpop_core::Transform {
    rect(90.0, 295.0, 900.0, 190.0)
}
pub(super) fn label_box() -> wordpop_core::Transform {
    rect(140.0, 225.0, 800.0, 56.0)
}
pub(super) fn timer_box() -> wordpop_core::Transform {
    rect(378.0, 1295.0, 324.0, 324.0)
}
pub(super) fn word_box() -> wordpop_core::Transform {
    rect(60.0, 860.0, 960.0, 170.0)
}
pub(super) fn underline_box() -> wordpop_core::Transform {
    rect(390.0, 1034.0, 300.0, 12.0)
}
pub(super) fn pron_box() -> wordpop_core::Transform {
    rect(270.0, 1075.0, 540.0, 100.0)
}
pub(super) fn headline_box() -> wordpop_core::Transform {
    rect(90.0, 520.0, 900.0, 360.0)
}
pub(super) fn cta_box() -> wordpop_core::Transform {
    rect(150.0, 930.0, 780.0, 130.0)
}

// ─── Colour and small shapes ────────────────────────────────────────────────

pub(super) fn c(hex: u32) -> Color {
    Color::hex(hex)
}

/// `hex` at `alpha` percent.
pub(super) fn ca(hex: u32, alpha_percent: u32) -> Color {
    Color::hex(hex).with_alpha((alpha_percent.min(100) * 255 / 100) as u8)
}

pub(super) fn slab(name: &str, x: f32, y: f32, w: f32, h: f32, color: Color) -> Element {
    shape(name, ShapeKind::Rectangle, rect(x, y, w, h), Some(Fill::solid(color)), None, 0.0)
}

pub(super) fn disc(name: &str, cx: f32, cy: f32, r: f32, color: Color) -> Element {
    circle(name, cx - r, cy - r, r * 2.0, color)
}

pub(super) fn oval(name: &str, cx: f32, cy: f32, rx: f32, ry: f32, color: Color) -> Element {
    shape(name, ShapeKind::Ellipse, rect(cx - rx, cy - ry, rx * 2.0, ry * 2.0), Some(Fill::solid(color)), None, 0.0)
}

pub(super) fn ring(name: &str, cx: f32, cy: f32, r: f32, color: Color, width: f32) -> Element {
    shape(name, ShapeKind::Ellipse, rect(cx - r, cy - r, r * 2.0, r * 2.0), None, Some(Stroke { color, width }), 0.0)
}

/// A straight stroke from one point to another, drawn as a thin rotated bar.
pub(super) fn bar(name: &str, from: (f32, f32), to: (f32, f32), thickness: f32, color: Color) -> Element {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let len = dx.hypot(dy).max(1.0);
    let (cx, cy) = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
    rotated(slab(name, cx - len / 2.0, cy - thickness / 2.0, len, thickness, color), dy.atan2(dx).to_degrees())
}

/// A polygon with a thin outline.
pub(super) fn outlined(name: &str, pts: &[(f32, f32)], fill: Color, line: Color, width: f32) -> Element {
    poly(name, pts, Some(Fill::solid(fill)), Some(Stroke { color: line, width }))
}

/// A four-pointed sparkle.
pub(super) fn sparkle(name: &str, cx: f32, cy: f32, r: f32, color: Color) -> Element {
    let k = r * 0.2;
    poly_solid(name, &[(cx, cy - r), (cx + k, cy - k), (cx + r, cy), (cx + k, cy + k), (cx, cy + r), (cx - k, cy + k), (cx - r, cy), (cx - k, cy - k)], color)
}

/// A starburst with `n` spikes.
pub(super) fn burst(name: &str, cx: f32, cy: f32, outer: f32, inner: f32, n: u32, fill: Color, line: Option<Stroke>) -> Element {
    let pts: Vec<(f32, f32)> = (0..n * 2)
        .map(|i| {
            let a = std::f32::consts::PI * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { outer } else { inner };
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    poly(name, &pts, Some(Fill::solid(fill)), line)
}

/// A strip with a torn, jagged top and bottom edge (paper torn by hand).
pub(super) fn torn(name: &str, x: f32, y: f32, w: f32, h: f32, teeth: u32, depth: f32, color: Color) -> Element {
    let mut pts = Vec::new();
    for i in 0..=teeth {
        let t = i as f32 / teeth as f32;
        let jag = if i % 2 == 0 { 0.0 } else { depth } + if i % 3 == 0 { depth * 0.4 } else { 0.0 };
        pts.push((x + w * t, y + jag));
    }
    for i in (0..=teeth).rev() {
        let t = i as f32 / teeth as f32;
        let jag = if i % 2 == 1 { 0.0 } else { depth } + if i % 4 == 0 { depth * 0.5 } else { 0.0 };
        pts.push((x + w * t, y + h - jag));
    }
    poly_solid(name, &pts, color)
}

/// Dots that shrink away from a corner: the printing dots of a comic or a pop-art print.
pub(super) fn halftone(scene: &mut Scene, name: &str, origin: (f32, f32), dir: (f32, f32), step: f32, cells: u32, biggest: f32, color: Color) {
    for gy in 0..cells {
        for gx in 0..cells {
            let d = biggest - (gx + gy) as f32 * biggest / (cells as f32 * 1.35);
            if d < 5.0 {
                continue;
            }
            let x = origin.0 + dir.0 * (gx as f32 * step + if gy % 2 == 1 { step / 2.0 } else { 0.0 });
            let y = origin.1 + dir.1 * (gy as f32 * step);
            scene.elements.push(disc(name, x, y, d / 2.0, color));
        }
    }
}

/// An isometric cube whose bottom corner is at (`cx`, `cy` + `s`): top, left and right faces.
pub(super) fn iso_cube(scene: &mut Scene, name: &str, cx: f32, cy: f32, s: f32, faces: [Color; 3]) {
    let k = 0.866 * s;
    scene.elements.push(poly_solid(name, &[(cx, cy - s), (cx + k, cy - s / 2.0), (cx, cy), (cx - k, cy - s / 2.0)], faces[0]));
    scene.elements.push(poly_solid(name, &[(cx - k, cy - s / 2.0), (cx, cy), (cx, cy + s), (cx - k, cy + s / 2.0)], faces[1]));
    scene.elements.push(poly_solid(name, &[(cx, cy), (cx + k, cy - s / 2.0), (cx + k, cy + s / 2.0), (cx, cy + s)], faces[2]));
}

/// A flat isometric diamond.
pub(super) fn iso_tile(name: &str, cx: f32, cy: f32, s: f32, color: Color) -> Element {
    let k = 0.866 * s;
    poly_solid(name, &[(cx, cy - s / 2.0), (cx + k, cy), (cx, cy + s / 2.0), (cx - k, cy)], color)
}

/// A soft lump of modelling clay: a shadow under it, a darker underside and a bright spot on top.
pub(super) fn clay(scene: &mut Scene, name: &str, cx: f32, cy: f32, rx: f32, ry: f32, color: Color, shade: Color) {
    let mut body = oval(name, cx, cy, rx, ry, color);
    if let wordpop_core::ElementKind::Shape(s) = &mut body.content {
        s.shadow = Some(Shadow { color: Color::BLACK.with_alpha(0x4A), offset: Vec2::new(0.0, ry * 0.22), blur: ry * 0.3 });
    }
    scene.elements.push(body);
    scene.elements.push(opacity(oval(name, cx + rx * 0.08, cy + ry * 0.42, rx * 0.8, ry * 0.5, shade), 0.5));
    scene.elements.push(opacity(oval(name, cx - rx * 0.3, cy - ry * 0.45, rx * 0.34, ry * 0.2, Color::WHITE), 0.42));
}

/// Two googly eyes with pupils looking `look` pixels sideways.
pub(super) fn eyes(scene: &mut Scene, name: &str, cx: f32, cy: f32, r: f32, look: f32) {
    for dx in [-r * 1.15, r * 1.15] {
        scene.elements.push(disc(name, cx + dx, cy, r, Color::WHITE));
        scene.elements.push(disc(name, cx + dx + look, cy + r * 0.12, r * 0.48, c(0x1A1A1A)));
        scene.elements.push(disc(name, cx + dx + look + r * 0.16, cy - r * 0.08, r * 0.14, Color::WHITE));
    }
}

/// Hard-edged text shadow.
pub(super) fn hard(color: Color, dx: f32, dy: f32) -> Option<Shadow> {
    Some(Shadow { color, offset: Vec2::new(dx, dy), blur: 0.0 })
}

pub(super) fn line_of(color: Color, width: f32) -> Option<Stroke> {
    Some(Stroke { color, width })
}
