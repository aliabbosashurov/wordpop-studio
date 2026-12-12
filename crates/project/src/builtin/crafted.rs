//! Designs with their own layout: Polaroid, Split Screen, Aurora Glass, Blueprint and Cinema.


use wordpop_core::{
    Background, Canvas, Color, Direction, Fill, FontSpec, Scene, Shadow, ShapeKind,
    Stroke, TEMPLATE_FORMAT_VERSION, Template, Theme, TimerPreset, Vec2,
};

use super::kit::*;
use super::common::*;

// ─── Polaroid ───────────────────────────────────────────────────────────────

#[must_use]
pub fn polaroid() -> Template {
    let ink = Color::hex(0x2A1E14);
    let cream = Color::hex(0xF6EBD6);
    let tomato = Color::hex(0xE4572E);
    let mustard = Color::hex(0xF4B942);
    let felt = Color::hex(0x2B5246);
    let heading = FontSpec::new("Fredoka", 700);
    let body = FontSpec::new("Nunito", 800);
    let bg = gradient(168.0, 0x2F5D50, None, 0x142B24);
    let deco = |scene: &mut Scene| {
        scene.elements.push(opacity(circle("Accent circle", -200.0, -170.0, 560.0, mustard), 0.16));
        scene.elements.push(opacity(circle("Teal circle", 740.0, 1560.0, 560.0, Color::hex(0x6FC3A8)), 0.14));
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    deco(&mut question);
    question.elements.push(text("Title", "What is this called?", style(&heading, 84.0, cream), rect(90.0, 295.0, 900.0, 190.0)).with_animation(slide_up(0, 300, 24.0)));
    let lift = Shadow { color: Color::BLACK.with_alpha(0x66), offset: Vec2::new(0.0, 22.0), blur: 40.0 };
    question.elements.push(rotated(card("Photo card", rect(190.0, 500.0, 700.0, 760.0), Color::WHITE, 14.0, Some(lift)), -3.0).with_animation(scale_in(0, 350, 0.94)));
    question.elements.push(rotated(image_slot("Photo", rect(240.0, 530.0, 600.0, 600.0), 6.0, None), -3.0).with_animation(scale_in(0, 350, 0.94)));
    question.elements.push(rotated(shape("Photo tape", ShapeKind::Rectangle, rect(440.0, 468.0, 200.0, 56.0), Some(Fill::solid(mustard.with_alpha(0xD0))), None, 4.0), 3.0));
    let mut stamp = timer_style(Color::WHITE, Color::BLACK.with_alpha(0x40), Color::WHITE, &heading);
    stamp.background = Some(Fill::solid(tomato));
    stamp.font_scale = 0.6;
    question.elements.push(timer("Timer", rect(378.0, 1295.0, 324.0, 324.0), TimerPreset::BigNumber, COUNTDOWN_MS, stamp).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    answer.elements.push(text("Word", "{{word}}", style(&heading, 120.0, cream), rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 14.0), Some(Fill::solid(mustard)), None, 7.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, ink), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(mustard), 50.0, 16.0).with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    deco(&mut outro);
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 92.0, cream), rect(90.0, 520.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&body, 42.0, Color::WHITE), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(tomato), 65.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: POLAROID.to_owned(),
        name: "Polaroid".to_owned(),
        description: "Deep green felt, a slightly tilted taped instant photo and a tomato-red stamp countdown.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: felt, text: cream, accent: tomato, secondary: mustard, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Split Screen ───────────────────────────────────────────────────────────

#[must_use]
pub fn split_screen() -> Template {
    let navy = Color::hex(0x0B1B3A);
    let yellow = Color::hex(0xFFC93C);
    let sky = Color::hex(0xDCE6F5);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 700);
    let bg = Background::solid(sky);

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    question.elements.push(image_slot("Photo", rect(0.0, 0.0, 1080.0, 1030.0), 0.0, None).with_animation(scale_in(0, 400, 1.05)));
    question.elements.push(shape("Panel", ShapeKind::Rectangle, rect(0.0, 1000.0, 1080.0, 980.0), Some(Fill::solid(navy)), None, 64.0));
    question.elements.push(
        panel_text("Title", "What is this called?", style(&heading, 66.0, navy), rect(110.0, 945.0, 860.0, 130.0), Fill::solid(Color::WHITE), 65.0, 30.0)
            .with_animation(slide_up(0, 300, 24.0)),
    );
    let mut ring = timer_style(yellow, Color::hex(0x24365F), Color::WHITE, &heading);
    ring.thickness = 24.0;
    question.elements.push(timer("Timer", rect(378.0, 1190.0, 324.0, 324.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg);
    answer.audio.push(reveal_sound());
    let mut word = style(&heading, 120.0, Color::WHITE);
    word.shadow = Some(Shadow { color: Color::BLACK.with_alpha(0x55), offset: Vec2::new(0.0, 8.0), blur: 18.0 });
    answer.elements.push(text("Word", "{{word}}", word, rect(60.0, 1200.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, navy), rect(270.0, 1380.0, 540.0, 100.0), Fill::solid(yellow), 50.0, 16.0).with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, Background::solid(navy));
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 92.0, Color::WHITE), rect(90.0, 520.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&heading, 42.0, navy), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(yellow), 65.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: SPLIT_SCREEN.to_owned(),
        name: "Split Screen".to_owned(),
        description: "Edge-to-edge photo on top, a deep navy panel below with a yellow countdown ring.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: sky, text: navy, accent: yellow, secondary: navy, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Aurora Glass ───────────────────────────────────────────────────────────

#[must_use]
pub fn aurora_glass() -> Template {
    let white = Color::WHITE;
    let teal = Color::hex(0x2DD4BF);
    let violet = Color::hex(0x8B5CF6);
    let pink = Color::hex(0xF472B6);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 700);
    let bg = gradient(160.0, 0x070B1A, None, 0x1A0F3A);
    let aurora = |scene: &mut Scene| {
        scene.elements.push(glow("Teal circle", -380.0, 150.0, 1100.0, teal, 0x88));
        scene.elements.push(glow("Accent circle", 380.0, -260.0, 1100.0, violet, 0xA0));
        scene.elements.push(glow("Accent circle", 0.0, 1120.0, 1200.0, pink, 0x70));
    };
    let glass = Fill::solid(white.with_alpha(0x1F));
    let rim = Some(Stroke { color: white.with_alpha(0x66), width: 3.0 });

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    aurora(&mut question);
    question.elements.push(text("Title", "What is this called?", style(&heading, 84.0, white), rect(90.0, 295.0, 900.0, 190.0)).with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(shape("Photo card", ShapeKind::Rectangle, rect(180.0, 500.0, 720.0, 760.0), Some(glass.clone()), rim, 56.0).with_animation(scale_in(0, 350, 0.94)));
    question.elements.push(image_slot("Photo", rect(206.0, 526.0, 668.0, 668.0), 38.0, None).with_animation(scale_in(0, 350, 0.94)));
    let mut ring = timer_style(teal, white.with_alpha(0x2A), white, &heading);
    ring.background = Some(Fill::solid(white.with_alpha(0x14)));
    ring.thickness = 22.0;
    question.elements.push(timer("Timer", rect(378.0, 1295.0, 324.0, 324.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    let mut word = style(&heading, 120.0, white);
    word.shadow = Some(Shadow { color: teal.with_alpha(0x99), offset: Vec2::new(0.0, 0.0), blur: 30.0 });
    answer.elements.push(text("Word", "{{word}}", word, rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(with_panel_stroke(
        panel_text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, white), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(white.with_alpha(0x26)), 50.0, 16.0).with_animation(fade_in(120, 250)),
        Stroke { color: white.with_alpha(0x66), width: 3.0 },
    ));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    aurora(&mut outro);
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 92.0, white), rect(90.0, 520.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&heading, 42.0, Color::hex(0x06121F)), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(teal), 65.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: AURORA_GLASS.to_owned(),
        name: "Aurora Glass".to_owned(),
        description: "Frosted-glass cards floating over soft teal, violet and pink aurora light.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: Color::hex(0x070B1A), text: white, accent: teal, secondary: violet, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Blueprint ──────────────────────────────────────────────────────────────

#[must_use]
pub fn blueprint() -> Template {
    let paper = Color::hex(0x0A2A4F);
    let line = Color::hex(0x7DD3FC);
    let heading = FontSpec::new("Poppins", 700);
    let body = FontSpec::new("Inter", 600);
    let bg = gradient(160.0, 0x0A2A4F, None, 0x0D4276);
    let ring = |name: &str, x: f32, y: f32, d: f32| {
        shape(name, ShapeKind::Ellipse, rect(x, y, d, d), None, Some(Stroke { color: line.with_alpha(0x3A), width: 3.0 }), 0.0)
    };
    // Compass rings in two corners, drawn as outlines like construction lines.
    let rings = |scene: &mut Scene| {
        scene.elements.push(ring("Accent circle", -300.0, -260.0, 900.0));
        scene.elements.push(ring("Accent circle", -150.0, -110.0, 600.0));
        scene.elements.push(ring("Teal circle", 620.0, 1480.0, 760.0));
        scene.elements.push(ring("Teal circle", 770.0, 1630.0, 460.0));
    };
    // Registration squares at the corners of the photo and a dimension line under it.
    let marks = |scene: &mut Scene| {
        let mark = |x: f32, y: f32, w: f32, h: f32| shape("Photo tape", ShapeKind::Rectangle, rect(x, y, w, h), Some(Fill::solid(line)), None, 0.0);
        for (x, y) in [(148.0, 488.0), (908.0, 488.0), (148.0, 1248.0), (908.0, 1248.0)] {
            scene.elements.push(mark(x, y, 24.0, 24.0));
        }
        scene.elements.push(mark(160.0, 1292.0, 760.0, 3.0));
        scene.elements.push(mark(160.0, 1280.0, 3.0, 27.0));
        scene.elements.push(mark(917.0, 1280.0, 3.0, 27.0));
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    rings(&mut question);
    let mut label = style(&body, 30.0, line);
    label.letter_spacing = 8.0;
    question.elements.push(text("Label", "VOCABULARY SHEET", label, rect(140.0, 225.0, 800.0, 56.0)).with_animation(fade_in(0, 250)));
    let mut title = style(&heading, 72.0, Color::WHITE);
    title.letter_spacing = 2.0;
    question.elements.push(upper(text("Title", "What is this called?", title, rect(90.0, 300.0, 900.0, 200.0))).with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(shape("Photo card", ShapeKind::Rectangle, rect(160.0, 500.0, 760.0, 760.0), None, Some(Stroke { color: line, width: 4.0 }), 8.0).with_animation(scale_in(0, 350, 0.96)));
    question.elements.push(image_slot("Photo", rect(200.0, 540.0, 680.0, 680.0), 4.0, None).with_animation(scale_in(0, 350, 0.96)));
    marks(&mut question);
    let mut gauge = timer_style(line, line.with_alpha(0x30), Color::WHITE, &heading);
    gauge.thickness = 18.0;
    gauge.segments = 12;
    question.elements.push(timer("Timer", rect(390.0, 1330.0, 300.0, 300.0), TimerPreset::Segmented, COUNTDOWN_MS, gauge).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    answer.elements.push(upper(text("Word", "{{word}}", style(&heading, 112.0, Color::WHITE), rect(60.0, 860.0, 960.0, 170.0))).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 6.0), Some(Fill::solid(line)), None, 0.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(with_panel_stroke(
        panel_text("Pronunciation", "{{pronunciation}}", style(&body, 52.0, line), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(line.with_alpha(0x14)), 12.0, 16.0).with_animation(fade_in(120, 250)),
        Stroke { color: line, width: 3.0 },
    ));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    rings(&mut outro);
    outro.elements.push(upper(text("Headline", "How many did you get right?", style(&heading, 80.0, Color::WHITE), rect(90.0, 520.0, 900.0, 360.0))).with_animation(pop(100, 450)));
    outro.elements.push(panel_text("Call to action", "Follow for a new word every day", style(&heading, 40.0, paper), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(line), 16.0, 24.0).with_animation(slide_up(350, 400, 50.0)));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: BLUEPRINT.to_owned(),
        name: "Blueprint".to_owned(),
        description: "A technical drawing: cyan linework on drafting blue, a registration-marked photo and a segmented gauge.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: paper, text: Color::WHITE, accent: line, secondary: line, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Cinema ─────────────────────────────────────────────────────────────────

#[must_use]
pub fn cinema() -> Template {
    let amber = Color::hex(0xF2A93B);
    let cream = Color::hex(0xF5E9CF);
    let film = Color::hex(0x3A3027);
    let black = Color::hex(0x0B0907);
    let heading = FontSpec::new("Poppins", 700);
    let body = FontSpec::new("Inter", 700);
    let bg = gradient(180.0, 0x16110C, None, 0x050403);
    let light = |scene: &mut Scene| scene.elements.push(glow("Accent circle", -60.0, 330.0, 1200.0, amber, 0x38));
    // A strip of film around the photo: sprocket holes down both edges.
    let strip = |scene: &mut Scene| {
        for row in 0..7 {
            let y = 520.0 + row as f32 * 105.0;
            for x in [158.0, 894.0] {
                scene.elements.push(shape("Photo tape", ShapeKind::Rectangle, rect(x, y, 28.0, 44.0), Some(Fill::solid(black)), None, 8.0));
            }
        }
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    light(&mut question);
    let mut label = style(&body, 30.0, amber);
    label.letter_spacing = 10.0;
    question.elements.push(text("Label", "NOW SHOWING", label, rect(140.0, 225.0, 800.0, 56.0)).with_animation(fade_in(0, 250)));
    question.elements.push(text("Title", "What is this called?", style(&heading, 80.0, cream), rect(90.0, 295.0, 900.0, 190.0)).with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(card("Photo card", rect(140.0, 480.0, 800.0, 800.0), film, 24.0, Some(Shadow { color: Color::BLACK.with_alpha(0x99), offset: Vec2::new(0.0, 24.0), blur: 48.0 })).with_animation(scale_in(0, 350, 0.95)));
    strip(&mut question);
    question.elements.push(image_slot("Photo", rect(204.0, 520.0, 672.0, 720.0), 10.0, None).with_animation(scale_in(0, 350, 0.95)));
    let mut counter = timer_style(amber, amber.with_alpha(0x33), amber, &heading);
    counter.background = Some(Fill::solid(film));
    counter.font_scale = 0.62;
    question.elements.push(timer("Timer", rect(340.0, 1385.0, 400.0, 140.0), TimerPreset::Digital, COUNTDOWN_MS, counter).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    light(&mut answer);
    answer.elements.push(text("Word", "{{word}}", style(&heading, 120.0, cream), rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 8.0), Some(Fill::solid(amber)), None, 4.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, black), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(amber), 50.0, 16.0).with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    light(&mut outro);
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 88.0, cream), rect(90.0, 520.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(panel_text("Call to action", "Follow for a new word every day", style(&heading, 42.0, black), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(amber), 65.0, 24.0).with_animation(slide_up(350, 400, 50.0)));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: CINEMA.to_owned(),
        name: "Cinema".to_owned(),
        description: "A frame of 35 mm film in a dark theatre, warm projector light and a film-counter countdown.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: black, text: cream, accent: amber, secondary: amber, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}
