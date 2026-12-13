//! Light-on-dark designs that share one layout and differ in colour, type and timer: Sunset Glow and Midnight Gold.


use wordpop_core::{
    Background, Canvas, Color, Fill, FontSpec, Scene, Shadow,
    Stroke, TEMPLATE_FORMAT_VERSION, Template, Theme, TimerPreset, Vec2,
};

use super::kit::*;
use super::common::*;

// ─── Shared builder for the light-on-dark looks ─────────────────────────────

/// Everything that differs between the white-text templates. Layout follows the
/// 9:16 safe zone: nothing important above y = 200 or below y = 1470, and
/// nothing in the right-hand button column.
struct Look {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    background: Background,
    text: Color,
    accent: Color,
    heading: FontSpec,
    body: FontSpec,
    photo_radius: f32,
    photo_stroke: Option<Stroke>,
    timer: TimerPreset,
    timer_primary: Color,
    timer_track: Color,
    timer_text: Color,
    timer_fill: Option<Color>,
    label: Option<&'static str>,
    pill_fill: Color,
    pill_text: Color,
    glow: [(Color, f32); 2],
}

fn build_look(l: Look) -> Template {
    let deco = |scene: &mut Scene| {
        scene.elements.push(opacity(circle("Accent circle", -240.0, -220.0, 700.0, l.glow[0].0), l.glow[0].1));
        scene.elements.push(opacity(circle("Teal circle", 700.0, 1560.0, 640.0, l.glow[1].0), l.glow[1].1));
    };
    let (photo_box, title_box, timer_box) = (rect(180.0, 520.0, 720.0, 720.0), rect(90.0, 300.0, 900.0, 200.0), rect(378.0, 1305.0, 324.0, 324.0));

    let mut question = Scene::new("Question", QUESTION_MS, l.background.clone());
    deco(&mut question);
    if let Some(label) = l.label {
        let mut st = style(&l.body, 32.0, l.accent);
        st.letter_spacing = 9.0;
        question.elements.push(text("Label", label, st, rect(140.0, 225.0, 800.0, 56.0)).with_animation(fade_in(0, 250)));
    }
    question.elements.push(text("Title", "What is this called?", style(&l.heading, 84.0, l.text), title_box).with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(image_slot("Photo", photo_box, l.photo_radius, l.photo_stroke).with_animation(scale_in(100, 350, 0.92)));
    let mut ts = timer_style(l.timer_primary, l.timer_track, l.timer_text, &l.heading);
    ts.background = l.timer_fill.map(Fill::solid);
    ts.thickness = 20.0;
    if matches!(l.timer, TimerPreset::BigNumber) {
        ts.font_scale = 0.6;
    }
    if matches!(l.timer, TimerPreset::MinimalCircle) {
        ts.thickness = 8.0;
        ts.font_scale = 0.4;
    }
    question.elements.push(timer("Timer", timer_box, l.timer, COUNTDOWN_MS, ts).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, l.background.clone());
    answer.transition_in = crossfade(250);
    answer.audio.push(reveal_sound());
    deco(&mut answer);
    answer.elements.push(image_slot("Photo", rect(240.0, 230.0, 600.0, 600.0), l.photo_radius * 600.0 / 700.0, l.photo_stroke));
    let mut word = style(&l.heading, 120.0, l.text);
    word.shadow = Some(Shadow { color: Color::BLACK.with_alpha(0x55), offset: Vec2::new(0.0, 8.0), blur: 18.0 });
    answer.elements.push(text("Word", "{{word}}", word, rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(
        panel_text("Pronunciation", "{{pronunciation}}", style(&l.body, 56.0, l.pill_text), rect(270.0, 1060.0, 540.0, 100.0), Fill::solid(l.pill_fill), 50.0, 16.0)
            .with_animation(fade_in(120, 250)),
    );

    let mut outro = Scene::new("Complete", OUTRO_MS, l.background.clone());
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    deco(&mut outro);
    outro.elements.push(text("Headline", "How many did you get right?", style(&l.heading, 92.0, l.text), rect(90.0, 520.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&l.heading, 42.0, l.pill_text), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(l.pill_fill), 65.0, 24.0)
            .with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: l.id.to_owned(),
        name: l.name.to_owned(),
        description: l.description.to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: l.text, text: l.text, accent: l.accent, secondary: l.timer_primary, heading_font: l.heading.clone(), body_font: l.body.clone() },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
        thumbnail: None,
    }
}

#[must_use]
pub fn sunset_glow() -> Template {
    let white = Color::hex(0xFFFFFF);
    build_look(Look {
        id: SUNSET_GLOW,
        name: "Sunset Glow",
        description: "Orange-to-violet sunset gradient, white type and a thin white countdown.",
        background: gradient(160.0, 0xFF8A3D, Some(0xE23E8B), 0x6A2BD9),
        text: white,
        accent: Color::hex(0xFFD93D),
        heading: FontSpec::new("Poppins", 800),
        body: FontSpec::new("Inter", 700),
        photo_radius: 64.0,
        photo_stroke: Some(Stroke { color: white, width: 12.0 }),
        timer: TimerPreset::MinimalCircle,
        timer_primary: white,
        timer_track: white.with_alpha(0x55),
        timer_text: white,
        timer_fill: None,
        label: Some("WORD OF THE DAY"),
        pill_fill: white,
        pill_text: Color::hex(0x6A2BD9),
        glow: [(Color::hex(0xFFD93D), 0.28), (Color::hex(0xFFFFFF), 0.14)],
    })
}

#[must_use]
pub fn midnight_gold() -> Template {
    let gold = Color::hex(0xD4AF37);
    build_look(Look {
        id: MIDNIGHT_GOLD,
        name: "Midnight Gold",
        description: "Black canvas, cream type, a round gold-framed photo and a gold progress ring.",
        background: Background::solid(Color::hex(0x0A0A0A)),
        text: Color::hex(0xF7F2E8),
        accent: gold,
        heading: FontSpec::new("Poppins", 800),
        body: FontSpec::new("Inter", 600),
        photo_radius: 360.0,
        photo_stroke: Some(Stroke { color: gold, width: 8.0 }),
        timer: TimerPreset::ProgressRing,
        timer_primary: gold,
        timer_track: Color::hex(0x2A2A2A),
        timer_text: Color::hex(0xF7F2E8),
        timer_fill: None,
        label: Some("VOCABULARY"),
        pill_fill: gold,
        pill_text: Color::hex(0x0A0A0A),
        glow: [(gold, 0.10), (gold, 0.07)],
    })
}
