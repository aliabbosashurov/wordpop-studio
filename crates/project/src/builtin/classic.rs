//! The five classic designs: Clean Educational, Modern Minimal, Playful Vocabulary, Neon Night and Bold Poster.


use wordpop_core::{
    Background, Canvas, Color, Direction, Easing, Fill, FontSpec, GradientStop, Scene, Shadow, ShapeKind,
    Stroke, TEMPLATE_FORMAT_VERSION, Template, TextAlign, Theme, TimerPreset, Transition, TransitionKind, Vec2,
};

use super::kit::*;
use super::common::*;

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
    let mut badge_style = style(&FontSpec::new("Poppins", 700), 34.0, navy);
    badge_style.letter_spacing = 4.0;
    question.elements.push(
        panel_text("Badge", "QUIZ TIME", badge_style, rect(380.0, 205.0, 320.0, 76.0), Fill::solid(yellow), 38.0, 12.0)
            .with_animation(pop(0, 450)),
    );
    question.elements.push(
        text("Title", "What is this called?", style(&heading, 84.0, navy), rect(90.0, 300.0, 900.0, 200.0))
            .with_animation(slide_up(100, 500, 40.0))
            .with_animation(fade_in(100, 400)),
    );
    question.elements.push(
        card("Photo card", rect(180.0, 520.0, 720.0, 720.0), Color::WHITE, 56.0, Some(soft_shadow(navy)))
            .with_animation(scale_in(200, 550, 0.9))
            .with_animation(fade_in(200, 350)),
    );
    question.elements.push(
        image_slot("Photo", rect(205.0, 545.0, 670.0, 670.0), 40.0, None)
            .with_animation(scale_in(200, 550, 0.9))
            .with_animation(fade_in(200, 350)),
    );
    let mut ring = timer_style(teal, Color::hex(0xE9E4D8), navy, &FontSpec::new("Poppins", 700));
    ring.background = Some(Fill::solid(Color::WHITE));
    ring.thickness = 22.0;
    question.elements.push(
        timer("Timer", rect(378.0, 1305.0, 324.0, 324.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring)
            .with_timing(TIMER_START_MS, None)
            .with_animation(pop(0, 400)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = crossfade(400);
    answer.audio.push(reveal_sound());
    deco(&mut answer);
    answer.elements.push(card("Photo card", rect(240.0, 230.0, 600.0, 600.0), Color::WHITE, 52.0, Some(soft_shadow(navy))));
    answer.elements.push(image_slot("Photo", rect(262.0, 252.0, 556.0, 556.0), 36.0, None));
    answer.elements.push(
        upper(text("Word", "{{word}}", style(&heading, 120.0, navy), rect(60.0, 860.0, 960.0, 160.0))).with_animation(pop(150, 550)),
    );
    answer.elements.push(
        shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 14.0), Some(Fill::solid(yellow)), None, 7.0)
            .with_animation(reveal(400, 350, Direction::Right)),
    );
    answer.elements.push(
        text("Pronunciation", "{{pronunciation}}", style(&body, 60.0, teal), rect(90.0, 1065.0, 900.0, 90.0))
            .with_animation(fade_in(450, 400))
            .with_animation(slide_up(450, 400, 20.0)),
    );

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(400);
    outro.audio.push(whoosh());
    deco(&mut outro);
    outro.elements.push(
        text("Headline", "How many did you get right?", style(&heading, 92.0, navy), rect(90.0, 520.0, 900.0, 360.0))
            .with_animation(pop(100, 550)),
    );
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&FontSpec::new("Poppins", 700), 44.0, navy), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(yellow), 65.0, 24.0)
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
        thumbnail: None,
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
    let mut label = style(&FontSpec::new("Inter", 600), 32.0, grey);
    label.letter_spacing = 8.0;
    question.elements.push(text("Label", "VOCABULARY", label, rect(140.0, 230.0, 800.0, 50.0)).with_animation(fade_in(0, 400)));
    question.elements.push(
        text("Title", "What is this called?", style(&heading, 80.0, ink), rect(90.0, 300.0, 900.0, 200.0))
            .with_animation(fade_in(100, 500)),
    );
    question.elements.push(image_slot("Photo", rect(180.0, 530.0, 720.0, 720.0), 12.0, None).with_animation(fade_in(250, 500)));
    question.elements.push(shape("Divider", ShapeKind::Line, rect(140.0, 1285.0, 800.0, 2.0), Some(Fill::solid(rule)), None, 0.0));
    let mut minimal = timer_style(ink, Color::hex(0xEEEEEE), ink, &FontSpec::new("Inter", 600));
    minimal.thickness = 6.0;
    minimal.font_scale = 0.4;
    question.elements.push(
        timer("Timer", rect(396.0, 1325.0, 288.0, 288.0), TimerPreset::MinimalCircle, COUNTDOWN_MS, minimal)
            .with_timing(TIMER_START_MS, None)
            .with_animation(fade_in(0, 300)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = crossfade(300);
    answer.audio.push(reveal_sound());
    answer.elements.push(image_slot("Photo", rect(240.0, 230.0, 600.0, 600.0), 12.0, None));
    answer.elements.push(text("Word", "{{word}}", style(&heading, 112.0, ink), rect(60.0, 860.0, 960.0, 160.0)).with_animation(fade_in(100, 400)));
    answer.elements.push(
        text("Pronunciation", "{{pronunciation}}", style(&FontSpec::new("Inter", 400), 54.0, grey), rect(90.0, 1035.0, 900.0, 90.0))
            .with_animation(fade_in(300, 400)),
    );
    answer.elements.push(
        shape("Divider", ShapeKind::Line, rect(440.0, 1160.0, 200.0, 2.0), Some(Fill::solid(rule)), None, 0.0)
            .with_animation(reveal(450, 400, Direction::Right)),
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
        thumbnail: Some(super::thumbnails::modern_minimal()),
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
            panel_text("Title", "What is this called?", style(&heading, 76.0, plum), rect(110.0, 305.0, 860.0, 170.0), Fill::solid(Color::WHITE), 48.0, 36.0),
            Stroke { color: pink, width: 6.0 },
        )
        .with_animation(pop(100, 600)),
    );
    question.elements.push(
        rotated(image_slot("Photo", rect(180.0, 510.0, 720.0, 720.0), 56.0, Some(Stroke { color: Color::WHITE, width: 18.0 })), -2.5)
            .with_animation(scale_in(250, 650, 0.6))
            .with_animation(fade_in(250, 300)),
    );
    let mut big = timer_style(pink, Color::WHITE, Color::WHITE, &heading);
    big.background = Some(Fill::solid(pink));
    big.font_scale = 0.6;
    question.elements.push(
        timer("Timer", rect(378.0, 1300.0, 324.0, 324.0), TimerPreset::BigNumber, COUNTDOWN_MS, big)
            .with_timing(TIMER_START_MS, None)
            .with_animation(pop(0, 450)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = Transition { kind: TransitionKind::Zoom, duration_ms: 450, easing: Easing::EaseOut };
    answer.audio.push(reveal_sound());
    confetti(&mut answer, ANSWER_MS);
    answer.elements.push(rotated(image_slot("Photo", rect(240.0, 230.0, 600.0, 600.0), 48.0, Some(Stroke { color: Color::WHITE, width: 16.0 })), 2.5));
    let mut word = style(&heading, 128.0, plum);
    word.outline = Some(Stroke { color: Color::WHITE, width: 8.0 });
    word.shadow = Some(Shadow { color: plum.with_alpha(0x33), offset: Vec2::new(0.0, 10.0), blur: 18.0 });
    answer.elements.push(
        text("Word", "{{word}}", word, rect(60.0, 860.0, 960.0, 190.0))
            .with_animation(wordpop_core::Animation::entrance(wordpop_core::AnimationKind::Pop, 150, 700, Easing::ElasticOut)),
    );
    answer.elements.push(
        panel_text("Pronunciation", "{{pronunciation}}", style(&FontSpec::new("Nunito", 800), 52.0, Color::WHITE), rect(270.0, 1075.0, 540.0, 110.0), Fill::solid(sky), 55.0, 16.0)
            .with_animation(pop(450, 500)),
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
        panel_text("Call to action", "Follow for more words", style(&FontSpec::new("Nunito", 800), 46.0, Color::WHITE), rect(170.0, 980.0, 740.0, 130.0), Fill::solid(pink), 65.0, 24.0)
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
        thumbnail: None,
    }
}

// ─── Neon Night ─────────────────────────────────────────────────────────────

#[must_use]
pub fn neon_night() -> Template {
    let white = Color::hex(0xF5F7FF);
    let cyan = Color::hex(0x22D3EE);
    let magenta = Color::hex(0xFF3EA5);
    let violet = Color::hex(0x7C3AED);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 600);
    let bg = Background {
        fill: Fill::LinearGradient {
            angle: 160.0,
            stops: vec![GradientStop { offset: 0.0, color: Color::hex(0x080B22) }, GradientStop { offset: 1.0, color: Color::hex(0x230C45) }],
        },
        image: None,
    };
    let glow = |scene: &mut Scene| {
        scene.elements.push(opacity(circle("Accent circle", -260.0, -200.0, 760.0, violet), 0.35));
        scene.elements.push(opacity(circle("Teal circle", 640.0, 1500.0, 700.0, magenta), 0.22));
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    glow(&mut question);
    let mut label = style(&FontSpec::new("Poppins", 700), 30.0, cyan);
    label.letter_spacing = 10.0;
    question.elements.push(text("Label", "GUESS THE WORD", label, rect(140.0, 220.0, 800.0, 60.0)).with_animation(fade_in(0, 250)));
    let mut title = style(&heading, 88.0, white);
    title.shadow = Some(Shadow { color: cyan.with_alpha(0x99), offset: Vec2::new(0.0, 0.0), blur: 30.0 });
    question.elements.push(text("Title", "What is this called?", title, rect(90.0, 290.0, 900.0, 200.0)).with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(
        image_slot("Photo", rect(180.0, 520.0, 720.0, 720.0), 44.0, Some(Stroke { color: cyan, width: 10.0 })).with_animation(scale_in(100, 350, 0.92)),
    );
    let mut ring = timer_style(magenta, Color::hex(0x2A2250), white, &heading);
    ring.thickness = 20.0;
    question.elements.push(
        timer("Timer", rect(378.0, 1305.0, 324.0, 324.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring)
            .with_timing(TIMER_START_MS, None)
            .with_animation(pop(0, 350)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = crossfade(250);
    answer.audio.push(reveal_sound());
    glow(&mut answer);
    answer.elements.push(image_slot("Photo", rect(240.0, 230.0, 600.0, 600.0), 40.0, Some(Stroke { color: magenta, width: 10.0 })));
    let mut word = style(&heading, 128.0, white);
    word.shadow = Some(Shadow { color: magenta.with_alpha(0xB0), offset: Vec2::new(0.0, 0.0), blur: 36.0 });
    answer.elements.push(upper(text("Word", "{{word}}", word, rect(40.0, 860.0, 1000.0, 170.0))).with_animation(pop(0, 350)));
    answer.elements.push(text("Pronunciation", "{{pronunciation}}", style(&body, 58.0, cyan), rect(90.0, 1050.0, 900.0, 100.0)).with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    glow(&mut outro);
    let mut head = style(&heading, 92.0, white);
    head.shadow = Some(Shadow { color: cyan.with_alpha(0x99), offset: Vec2::new(0.0, 0.0), blur: 30.0 });
    outro.elements.push(text("Headline", "How many did you get right?", head, rect(90.0, 640.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&FontSpec::new("Poppins", 700), 42.0, white), rect(150.0, 1080.0, 780.0, 130.0), Fill::solid(magenta), 65.0, 24.0)
            .with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: NEON_NIGHT.to_owned(),
        name: "Neon Night".to_owned(),
        description: "Dark midnight gradient with glowing cyan and magenta accents.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: Color::hex(0x080B22), text: white, accent: magenta, secondary: cyan, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
        thumbnail: None,
    }
}

// ─── Bold Poster ────────────────────────────────────────────────────────────

#[must_use]
pub fn bold_poster() -> Template {
    let ink = Color::hex(0x141414);
    let yellow = Color::hex(0xFFD60A);
    let red = Color::hex(0xFF4D2E);
    let cream = Color::hex(0xFFF7D6);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 700);
    let bg = Background::solid(yellow);
    let left = |mut el: wordpop_core::Element| {
        if let wordpop_core::ElementKind::Text(t) = &mut el.content {
            t.style.align = TextAlign::Left;
        }
        el
    };
    let hard = Shadow { color: ink, offset: Vec2::new(18.0, 18.0), blur: 0.0 };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    question.elements.push(
        panel_text("Badge", "QUIZ", style(&heading, 36.0, Color::WHITE), rect(80.0, 205.0, 190.0, 76.0), Fill::solid(ink), 14.0, 12.0).with_animation(pop(0, 250)),
    );
    question.elements.push(left(text("Title", "What is this called?", style(&heading, 96.0, ink), rect(80.0, 310.0, 920.0, 220.0))).with_animation(slide_up(0, 300, 24.0)));
    question.elements.push(card("Photo card", rect(130.0, 550.0, 700.0, 700.0), Color::WHITE, 28.0, Some(hard)).with_animation(scale_in(100, 350, 0.94)));
    question.elements.push(image_slot("Photo", rect(150.0, 570.0, 660.0, 660.0), 18.0, None).with_animation(scale_in(100, 350, 0.94)));
    let mut big = timer_style(Color::WHITE, ink, Color::WHITE, &heading);
    big.background = Some(Fill::solid(red));
    big.font_scale = 0.6;
    question.elements.push(
        timer("Timer", rect(390.0, 1315.0, 300.0, 300.0), TimerPreset::BigNumber, COUNTDOWN_MS, big)
            .with_timing(TIMER_START_MS, None)
            .with_animation(pop(0, 350)),
    );

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.transition_in = Transition { kind: TransitionKind::Zoom, duration_ms: 250, easing: Easing::EaseOut };
    answer.audio.push(reveal_sound());
    answer.elements.push(card("Photo card", rect(240.0, 230.0, 600.0, 600.0), Color::WHITE, 28.0, Some(hard)));
    answer.elements.push(image_slot("Photo", rect(260.0, 250.0, 560.0, 560.0), 18.0, None));
    answer.elements.push(
        panel_text("Word", "{{word}}", style(&heading, 124.0, Color::WHITE), rect(80.0, 860.0, 920.0, 180.0), Fill::solid(ink), 24.0, 20.0).with_animation(pop(0, 350)),
    );
    answer.elements.push(
        panel_text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, ink), rect(270.0, 1070.0, 540.0, 100.0), Fill::solid(cream), 55.0, 16.0).with_animation(fade_in(120, 250)),
    );

    let mut outro = Scene::new("Complete", OUTRO_MS, Background::solid(ink));
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 96.0, yellow), rect(90.0, 620.0, 900.0, 380.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&heading, 42.0, ink), rect(150.0, 1080.0, 780.0, 130.0), Fill::solid(yellow), 24.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: BOLD_POSTER.to_owned(),
        name: "Bold Poster".to_owned(),
        description: "Loud yellow poster style: left-aligned title, hard black shadows, red countdown.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: yellow, text: ink, accent: red, secondary: ink, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
        thumbnail: None,
    }
}
