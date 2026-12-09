//! The three initial templates.

use std::collections::BTreeMap;

use wordpop_core::{
    AudioClip, Background, Canvas, Color, Direction, Easing, Fill, FontSpec, GradientStop, Scene, Shadow, ShapeKind,
    Stroke, TEMPLATE_FORMAT_VERSION, Template, Theme, TimerPreset, Transition, TransitionKind, Vec2,
};

use super::kit::*;

pub const CLEAN_EDUCATIONAL: &str = "builtin.clean-educational";
pub const MODERN_MINIMAL: &str = "builtin.modern-minimal";
pub const PLAYFUL_VOCABULARY: &str = "builtin.playful-vocabulary";

/// Durations shared by the built-in quiz layouts (milliseconds).
const QUESTION_MS: u32 = 4_000;
const ANSWER_MS: u32 = 4_000;
const OUTRO_MS: u32 = 3_000;
const TIMER_START_MS: u32 = 600;
const COUNTDOWN_MS: u32 = 3_000;

fn sample() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("word".to_owned(), "Pencil".to_owned()),
        ("pronunciation".to_owned(), "/ˈpensəl/".to_owned()),
        ("definition".to_owned(), "A tool used for writing or drawing.".to_owned()),
    ])
}

fn crossfade(ms: u32) -> Transition {
    Transition { kind: TransitionKind::Crossfade, duration_ms: ms, easing: Easing::EaseInOut }
}

fn reveal_sound() -> AudioClip {
    let mut clip = AudioClip::new("Answer reveal", builtin_sound("answer-reveal/chime.wav"), 120);
    clip.volume = 0.8;
    clip
}

fn whoosh() -> AudioClip {
    let mut clip = AudioClip::new("Transition", builtin_sound("transitions/whoosh.wav"), 0);
    clip.volume = 0.5;
    clip
}

#[must_use]
pub fn default_theme() -> Theme {
    clean_educational().theme
}

/// Every built-in template.
#[must_use]
pub fn all() -> Vec<Template> {
    vec![clean_educational(), modern_minimal(), playful_vocabulary()]
}

// ─── Clean Educational ──────────────────────────────────────────────────────

#[must_use]
pub fn clean_educational() -> Template {
    let navy = Color::hex(0x1B2A4A);
    let yellow = Color::hex(0xF4C430);
    let teal = Color::hex(0x149C94);
    let paper = Color::hex(0xFAF6EE);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 500);
    let bg = Background::solid(paper);

    let deco = |scene: &mut Scene| {
        scene.elements.push(opacity(circle("Accent circle", 760.0, -160.0, 460.0, yellow), 0.9).with_animation(fade_in(0, 500)));
        scene.elements.push(opacity(circle("Teal circle", -140.0, 1660.0, 360.0, teal), 0.16).with_animation(fade_in(0, 500)));
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    deco(&mut question);
    let mut badge_style = style(&FontSpec::new("Poppins", 700), 30.0, navy);
    badge_style.letter_spacing = 4.0;
    question.elements.push(
        panel_text("Badge", "QUIZ TIME", badge_style, rect(380.0, 150.0, 320.0, 76.0), Fill::solid(yellow), 38.0, 12.0)
            .with_animation(pop(0, 450)),
    );
    question.elements.push(
        text("Title", "What is this called?", style(&heading, 84.0, navy), rect(90.0, 260.0, 900.0, 230.0))
            .with_animation(slide_up(100, 500, 40.0))
            .with_animation(fade_in(100, 400)),
    );
    question.elements.push(
        card("Photo card", rect(110.0, 540.0, 860.0, 860.0), Color::WHITE, 56.0, Some(soft_shadow(navy)))
            .with_animation(scale_in(200, 550, 0.9))
            .with_animation(fade_in(200, 350)),
    );
    question.elements.push(
        image_slot("Photo", rect(140.0, 570.0, 800.0, 800.0), 40.0, None)
            .with_animation(scale_in(200, 550, 0.9))
            .with_animation(fade_in(200, 350)),
    );
    let mut ring = timer_style(teal, Color::hex(0xE9E4D8), navy, &FontSpec::new("Poppins", 700));
    ring.background = Some(Fill::solid(Color::WHITE));
    ring.thickness = 22.0;
    question.elements.push(
        timer("Timer", rect(400.0, 1500.0, 280.0, 280.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring)
            .with_timing(TIMER_START_MS, None)
            .with_animation(pop(0, 400)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = crossfade(400);
    answer.audio.push(reveal_sound());
    deco(&mut answer);
    answer.elements.push(card("Photo card", rect(190.0, 240.0, 700.0, 700.0), Color::WHITE, 52.0, Some(soft_shadow(navy))));
    answer.elements.push(image_slot("Photo", rect(215.0, 265.0, 650.0, 650.0), 36.0, None));
    answer.elements.push(
        upper(text("Word", "{{word}}", style(&heading, 120.0, navy), rect(60.0, 1000.0, 960.0, 170.0))).with_animation(pop(150, 550)),
    );
    answer.elements.push(
        shape("Underline", ShapeKind::Rectangle, rect(390.0, 1178.0, 300.0, 14.0), Some(Fill::solid(yellow)), None, 7.0)
            .with_animation(reveal(400, 350, Direction::Right)),
    );
    answer.elements.push(
        text("Pronunciation", "{{pronunciation}}", style(&body, 60.0, teal), rect(90.0, 1215.0, 900.0, 100.0))
            .with_animation(fade_in(450, 400))
            .with_animation(slide_up(450, 400, 20.0)),
    );
    answer.elements.push(
        panel_text("Definition", "“{{definition}}”", style(&body, 46.0, navy), rect(110.0, 1370.0, 860.0, 260.0), Fill::solid(Color::WHITE), 36.0, 40.0)
            .with_animation(fade_in(650, 400))
            .with_animation(slide_up(650, 450, 40.0)),
    );

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(400);
    outro.audio.push(whoosh());
    deco(&mut outro);
    outro.elements.push(
        text("Headline", "How many did you get right?", style(&heading, 92.0, navy), rect(90.0, 640.0, 900.0, 360.0))
            .with_animation(pop(100, 550)),
    );
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&FontSpec::new("Poppins", 700), 44.0, navy), rect(150.0, 1080.0, 780.0, 130.0), Fill::solid(yellow), 65.0, 24.0)
            .with_animation(slide_up(400, 500, 60.0))
            .with_animation(fade_in(400, 400)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: CLEAN_EDUCATIONAL.to_owned(),
        name: "Clean Educational".to_owned(),
        description: "Warm off-white paper, navy type, yellow accents and a teal countdown ring.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: paper, text: navy, accent: yellow, secondary: teal, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Modern Minimal ─────────────────────────────────────────────────────────

#[must_use]
pub fn modern_minimal() -> Template {
    let ink = Color::hex(0x111111);
    let grey = Color::hex(0x8A8A8A);
    let rule = Color::hex(0xE6E6E6);
    let heading = FontSpec::new("Inter", 800);
    let body = FontSpec::new("Inter", 400);
    let bg = Background::solid(Color::WHITE);

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    let mut label = style(&FontSpec::new("Inter", 600), 28.0, grey);
    label.letter_spacing = 8.0;
    question.elements.push(text("Label", "VOCABULARY", label, rect(140.0, 170.0, 800.0, 50.0)).with_animation(fade_in(0, 400)));
    question.elements.push(
        text("Title", "What is this called?", style(&heading, 80.0, ink), rect(90.0, 240.0, 900.0, 220.0))
            .with_animation(fade_in(100, 500)),
    );
    question.elements.push(image_slot("Photo", rect(120.0, 520.0, 840.0, 840.0), 12.0, None).with_animation(fade_in(250, 500)));
    question.elements.push(shape("Divider", ShapeKind::Line, rect(140.0, 1440.0, 800.0, 2.0), Some(Fill::solid(rule)), None, 0.0));
    let mut minimal = timer_style(ink, Color::hex(0xEEEEEE), ink, &FontSpec::new("Inter", 600));
    minimal.thickness = 6.0;
    minimal.font_scale = 0.4;
    question.elements.push(
        timer("Timer", rect(440.0, 1530.0, 200.0, 200.0), TimerPreset::MinimalCircle, COUNTDOWN_MS, minimal)
            .with_timing(TIMER_START_MS, None)
            .with_animation(fade_in(0, 300)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = crossfade(300);
    answer.audio.push(reveal_sound());
    answer.elements.push(image_slot("Photo", rect(220.0, 260.0, 640.0, 640.0), 12.0, None));
    answer.elements.push(text("Word", "{{word}}", style(&heading, 112.0, ink), rect(60.0, 990.0, 960.0, 160.0)).with_animation(fade_in(100, 400)));
    answer.elements.push(
        text("Pronunciation", "{{pronunciation}}", style(&FontSpec::new("Inter", 400), 54.0, grey), rect(90.0, 1150.0, 900.0, 90.0))
            .with_animation(fade_in(300, 400)),
    );
    answer.elements.push(
        shape("Divider", ShapeKind::Line, rect(440.0, 1290.0, 200.0, 2.0), Some(Fill::solid(rule)), None, 0.0)
            .with_animation(reveal(450, 400, Direction::Right)),
    );
    answer.elements.push(
        text("Definition", "{{definition}}", style(&body, 44.0, Color::hex(0x333333)), rect(140.0, 1340.0, 800.0, 240.0))
            .with_animation(fade_in(550, 450)),
    );

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.elements.push(text("Headline", "That’s all for today.", style(&heading, 84.0, ink), rect(90.0, 760.0, 900.0, 240.0)).with_animation(fade_in(0, 500)));
    outro.elements.push(text("Subline", "See you tomorrow.", style(&body, 48.0, grey), rect(90.0, 1000.0, 900.0, 100.0)).with_animation(fade_in(400, 500)));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: MODERN_MINIMAL.to_owned(),
        name: "Modern Minimal".to_owned(),
        description: "White canvas, black type and a thin circular timer. Nothing extra.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: Color::WHITE, text: ink, accent: ink, secondary: grey, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Playful Vocabulary ─────────────────────────────────────────────────────

#[must_use]
pub fn playful_vocabulary() -> Template {
    let plum = Color::hex(0x3B2C5A);
    let pink = Color::hex(0xFF7AA8);
    let sky = Color::hex(0x6BC6FF);
    let sun = Color::hex(0xFFD166);
    let mint = Color::hex(0x7BE0AD);
    let heading = FontSpec::new("Fredoka", 700);
    let body = FontSpec::new("Nunito", 700);
    let bg = Background {
        fill: Fill::LinearGradient {
            angle: 110.0,
            stops: vec![GradientStop { offset: 0.0, color: Color::hex(0xFFE3EC) }, GradientStop { offset: 1.0, color: Color::hex(0xE6E0FF) }],
        },
        image: None,
    };
    let confetti = |scene: &mut Scene, duration: u32| {
        for (i, (x, y, d, c)) in [(70.0, 120.0, 70.0, sun), (930.0, 260.0, 54.0, sky), (40.0, 1380.0, 60.0, mint), (960.0, 1460.0, 80.0, pink), (880.0, 1800.0, 46.0, sun)]
            .into_iter()
            .enumerate()
        {
            let period = 1400 + 180 * i as u32;
            scene.elements.push(circle("Confetti", x, y, d, c).with_animation(pulse(0.12, period, duration)));
        }
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    confetti(&mut question, QUESTION_MS);
    question.elements.push(
        with_panel_stroke(
            panel_text("Title", "What is this called?", style(&heading, 76.0, plum), rect(110.0, 180.0, 860.0, 250.0), Fill::solid(Color::WHITE), 48.0, 36.0),
            Stroke { color: pink, width: 6.0 },
        )
        .with_animation(pop(100, 600)),
    );
    question.elements.push(
        rotated(image_slot("Photo", rect(150.0, 520.0, 780.0, 780.0), 56.0, Some(Stroke { color: Color::WHITE, width: 18.0 })), -2.5)
            .with_animation(scale_in(250, 650, 0.6))
            .with_animation(fade_in(250, 300)),
    );
    let mut big = timer_style(pink, Color::WHITE, Color::WHITE, &heading);
    big.background = Some(Fill::solid(pink));
    big.font_scale = 0.6;
    question.elements.push(
        timer("Timer", rect(400.0, 1460.0, 280.0, 280.0), TimerPreset::BigNumber, COUNTDOWN_MS, big)
            .with_timing(TIMER_START_MS, None)
            .with_animation(pop(0, 450)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = Transition { kind: TransitionKind::Zoom, duration_ms: 450, easing: Easing::EaseOut };
    answer.audio.push(reveal_sound());
    confetti(&mut answer, ANSWER_MS);
    answer.elements.push(rotated(image_slot("Photo", rect(230.0, 220.0, 620.0, 620.0), 48.0, Some(Stroke { color: Color::WHITE, width: 16.0 })), 2.5));
    let mut word = style(&heading, 128.0, plum);
    word.outline = Some(Stroke { color: Color::WHITE, width: 8.0 });
    word.shadow = Some(Shadow { color: plum.with_alpha(0x33), offset: Vec2::new(0.0, 10.0), blur: 18.0 });
    answer.elements.push(
        text("Word", "{{word}}", word, rect(60.0, 940.0, 960.0, 190.0))
            .with_animation(wordpop_core::Animation::entrance(wordpop_core::AnimationKind::Pop, 150, 700, Easing::ElasticOut)),
    );
    answer.elements.push(
        panel_text("Pronunciation", "{{pronunciation}}", style(&FontSpec::new("Nunito", 800), 52.0, Color::WHITE), rect(270.0, 1150.0, 540.0, 110.0), Fill::solid(sky), 55.0, 16.0)
            .with_animation(pop(450, 500)),
    );
    answer.elements.push(
        panel_text("Definition", "{{definition}}", style(&body, 44.0, plum), rect(110.0, 1320.0, 860.0, 280.0), Fill::solid(Color::WHITE), 44.0, 40.0)
            .with_animation(slide_up(650, 550, 80.0))
            .with_animation(fade_in(650, 300)),
    );

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = Transition { kind: TransitionKind::Zoom, duration_ms: 450, easing: Easing::EaseOut };
    outro.audio.push(whoosh());
    confetti(&mut outro, OUTRO_MS);
    outro.elements.push(
        text("Headline", "Great job!", style(&heading, 140.0, plum), rect(90.0, 700.0, 900.0, 220.0))
            .with_animation(wordpop_core::Animation::entrance(wordpop_core::AnimationKind::Pop, 100, 800, Easing::BounceOut)),
    );
    outro.elements.push(
        panel_text("Call to action", "Follow for more words ✨", style(&FontSpec::new("Nunito", 800), 46.0, Color::WHITE), rect(170.0, 980.0, 740.0, 130.0), Fill::solid(pink), 65.0, 24.0)
            .with_animation(pop(500, 500)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: PLAYFUL_VOCABULARY.to_owned(),
        name: "Playful Vocabulary".to_owned(),
        description: "Pastel gradient, rounded panels, bouncy animations and a big pop-up countdown.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: Color::hex(0xFFE3EC), text: plum, accent: pink, secondary: sky, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}
