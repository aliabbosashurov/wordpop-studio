//! The three initial templates.

use std::collections::BTreeMap;

use wordpop_core::{
    AudioClip, Background, Canvas, Color, Direction, Easing, Fill, FontSpec, GradientStop, Scene, Shadow, ShapeKind,
    Stroke, TEMPLATE_FORMAT_VERSION, Template, TextAlign, Theme, TimerPreset, Transform, Transition, TransitionKind, Vec2,
};

use super::kit::*;

pub const CLEAN_EDUCATIONAL: &str = "builtin.clean-educational";
pub const MODERN_MINIMAL: &str = "builtin.modern-minimal";
pub const PLAYFUL_VOCABULARY: &str = "builtin.playful-vocabulary";
pub const NEON_NIGHT: &str = "builtin.neon-night";
pub const BOLD_POSTER: &str = "builtin.bold-poster";
pub const SUNSET_GLOW: &str = "builtin.sunset-glow";
pub const OCEAN_DEEP: &str = "builtin.ocean-deep";
pub const MIDNIGHT_GOLD: &str = "builtin.midnight-gold";
pub const POLAROID: &str = "builtin.polaroid";
pub const SPLIT_SCREEN: &str = "builtin.split-screen";
pub const AURORA_GLASS: &str = "builtin.aurora-glass";

/// Durations shared by the built-in quiz layouts (milliseconds).
const QUESTION_MS: u32 = 4_000;
const ANSWER_MS: u32 = 1_000;
const OUTRO_MS: u32 = 3_000;
const TIMER_START_MS: u32 = 300;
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
    let mut clip = AudioClip::new("Transition", builtin_sound("transitions/whoosh-1.wav"), 0);
    clip.volume = 1.0;
    clip
}

#[must_use]
pub fn default_theme() -> Theme {
    clean_educational().theme
}

/// Every built-in template.
#[must_use]
pub fn all() -> Vec<Template> {
    vec![clean_educational(), modern_minimal(), playful_vocabulary(), neon_night(), bold_poster(), sunset_glow(), ocean_deep(), midnight_gold(), polaroid(), split_screen(), aurora_glass()].into_iter().map(hook_first).map(quick_answer).map(continuous_answer).map(add_hud).collect()
}

/// Shows the answer immediately: its entrances start at once and finish fast,
/// so the whole reveal fits in the short answer scene.
#[must_use]
pub fn quick_answer(mut template: Template) -> Template {
    for scene in template.item.iter_mut().skip(1) {
        scene.transition_in.duration_ms = scene.transition_in.duration_ms.min(250);
        for el in &mut scene.elements {
            for a in &mut el.animations {
                a.delay_ms = a.delay_ms.min(300) / 2;
                a.duration_ms = a.duration_ms.min(380);
            }
        }
    }
    template
}

/// The answer takes the countdown's place instead of replacing the whole
/// screen: the title, photo and decorations stay exactly where they were (and
/// don't animate again), and the word and its pronunciation appear where the
/// timer was. Nothing jumps, so the eye stays on the picture.
#[must_use]
pub fn continuous_answer(mut template: Template) -> Template {
    use wordpop_core::{Element, ElementKind};
    if template.item.len() < 2 {
        return template;
    }
    let question = template.item[0].clone();
    let Some(timer_y) = question.elements.iter().find(|e| matches!(e.content, ElementKind::Timer(_))).map(|e| e.transform.y) else {
        return template;
    };
    let answer = &mut template.item[1];
    let (mut word, mut underline, mut pron) = (None, None, None);
    for el in answer.elements.drain(..) {
        match el.name.as_str() {
            "Word" => word = Some(el),
            "Underline" => underline = Some(el),
            "Pronunciation" => pron = Some(el),
            _ => {}
        }
    }
    let mut elements: Vec<Element> = question
        .elements
        .iter()
        .filter(|e| !matches!(e.content, ElementKind::Timer(_)))
        .cloned()
        .map(|mut e| {
            e.animations.clear();
            e.id = wordpop_core::new_id();
            e
        })
        .collect();
    // Title below the photo (photo-first layouts): the answer takes the title's place.
    let title_y = question.elements.iter().find(|e| e.name == "Title").map(|e| e.transform.y);
    let photo_bottom = question.elements.iter().find(|e| e.name == "Photo").map(|e| e.transform.y + e.transform.height);
    let title_below = matches!((photo_bottom, title_y), (Some(b), Some(t)) if t >= b - 20.0);
    if title_below {
        elements.retain(|e| e.name != "Title");
    }
    let timer_h = question.elements.iter().find(|e| matches!(e.content, ElementKind::Timer(_))).map_or(220.0, |e| e.transform.height);
    let top = if title_below { title_y.unwrap_or(timer_y) } else { timer_y + (timer_h - 254.0) / 2.0 };
    if let Some(mut w) = word {
        w.transform.y = top;
        w.transform.height = 140.0;
        elements.push(w);
    }
    if let Some(mut u) = underline {
        u.transform.y = top + 134.0;
        elements.push(u);
    }
    if let Some(mut p) = pron {
        p.transform.y = top + 152.0;
        p.transform.height = 110.0;
        elements.push(p);
    }
    answer.elements = elements;
    answer.transition_in = Transition { kind: TransitionKind::Crossfade, duration_ms: 150, easing: Easing::EaseInOut };
    template
}

/// Look of the language flag and the "1/3" counter, per template.
struct Hud {
    flag: Transform,
    flag_radius: f32,
    flag_stroke: Option<Stroke>,
    pill: Transform,
    pill_fill: Color,
    pill_text: Color,
    pill_font: FontSpec,
    pill_radius: f32,
}

fn hud_for(id: &str) -> Hud {
    // Flag, badge and counter share one row: same top (205) and same height (76).
    let flag = rect(84.0, 205.0, 76.0, 76.0);
    let pill = rect(806.0, 205.0, 190.0, 76.0);
    let ring = |c: u32, w: f32| Some(Stroke { color: Color::hex(c), width: w });
    let (flag, flag_radius, flag_stroke, pill, fill, text, font, radius) = match id {
        CLEAN_EDUCATIONAL => (flag, 38.0, ring(0xF4C430, 6.0), pill, 0x1B2A4A, 0xFFFFFF, FontSpec::new("Poppins", 700), 38.0),
        MODERN_MINIMAL => (flag, 12.0, ring(0xE6E6E6, 3.0), pill, 0xF1F1F1, 0x111111, FontSpec::new("Inter", 700), 12.0),
        PLAYFUL_VOCABULARY => (flag, 38.0, ring(0xFFFFFF, 7.0), pill, 0xFF7AA8, 0xFFFFFF, FontSpec::new("Fredoka", 700), 38.0),
        NEON_NIGHT => (flag, 38.0, ring(0x22D3EE, 5.0), pill, 0x7C3AED, 0xFFFFFF, FontSpec::new("Poppins", 700), 38.0),
        BOLD_POSTER => (rect(300.0, 205.0, 76.0, 76.0), 14.0, ring(0x141414, 6.0), pill, 0x141414, 0xFFD60A, FontSpec::new("Poppins", 800), 14.0),
        SUNSET_GLOW => (flag, 38.0, ring(0xFFFFFF, 6.0), pill, 0xFFFFFF, 0x6A2BD9, FontSpec::new("Poppins", 700), 38.0),
        OCEAN_DEEP => (flag, 22.0, ring(0x5EEAD4, 6.0), pill, 0x5EEAD4, 0x03234A, FontSpec::new("Fredoka", 700), 22.0),
        POLAROID => (flag, 38.0, ring(0xF4B942, 6.0), pill, 0xE4572E, 0xFFFFFF, FontSpec::new("Fredoka", 700), 38.0),
        SPLIT_SCREEN => (flag, 38.0, ring(0xFFFFFF, 6.0), pill, 0x0B1B3A, 0xFFC93C, FontSpec::new("Poppins", 800), 38.0),
        AURORA_GLASS => (flag, 38.0, ring(0xFFFFFF, 4.0), pill, 0x2DD4BF, 0x06121F, FontSpec::new("Poppins", 700), 38.0),
        _ => (flag, 38.0, ring(0xD4AF37, 6.0), pill, 0xD4AF37, 0x0A0A0A, FontSpec::new("Poppins", 700), 38.0),
    };
    Hud { flag, flag_radius, flag_stroke, pill, pill_fill: Color::hex(fill), pill_text: Color::hex(text), pill_font: font, pill_radius: radius }
}

/// Adds the language flag (default English) and the question counter
/// (`{{progress}}`, filled in when the video is built) to every question and
/// answer scene, styled to match the template.
#[must_use]
pub fn add_hud(mut template: Template) -> Template {
    let hud = hud_for(&template.id);
    for scene in &mut template.item {
        scene.elements.push(flag(hud.flag, hud.flag_radius, hud.flag_stroke, "us"));
        scene.elements.push(panel_text(
            "Progress",
            "{{progress}}",
            style(&hud.pill_font, 36.0, hud.pill_text),
            hud.pill,
            Fill::solid(hud.pill_fill),
            hud.pill_radius,
            10.0,
        ));
    }
    template
}

/// Makes the opening scene readable from the very first frame.
///
/// Short-form viewers decide within a second whether to keep watching, so the
/// first scene must never start empty: entrances begin immediately, finish in a
/// quarter of a second and never start from fully transparent.
#[must_use]
pub fn hook_first(mut template: Template) -> Template {
    use wordpop_core::AnimationKind;
    let first = template.intro.first_mut().or_else(|| template.item.first_mut());
    if let Some(scene) = first {
        for el in &mut scene.elements {
            if let wordpop_core::ElementKind::Timer(t) = &el.content {
                // Leave the screen right after "1" instead of lingering on "0".
                el.timing.duration_ms = Some(t.countdown_ms + 250);
                el.animations.push(wordpop_core::Animation::exit(AnimationKind::FadeOut, 220));
            }
            el.animations.retain_mut(|a| {
                a.delay_ms = 0;
                a.duration_ms = a.duration_ms.min(260);
                match &mut a.kind {
                    AnimationKind::FadeIn => false,
                    AnimationKind::Pop => {
                        a.kind = AnimationKind::ScaleIn { from: 0.88 };
                        true
                    }
                    AnimationKind::ScaleIn { from } => {
                        *from = from.max(0.9);
                        true
                    }
                    AnimationKind::SlideIn { distance, .. } => {
                        *distance = distance.min(28.0);
                        true
                    }
                    _ => true,
                }
            });
        }
    }
    template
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
    }
}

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
    /// Photo above the title instead of below it.
    photo_first: bool,
    label: Option<&'static str>,
    pill_fill: Color,
    pill_text: Color,
    glow: [(Color, f32); 2],
}

fn build_look(l: Look) -> Template {
    let mut deco = |scene: &mut Scene| {
        scene.elements.push(opacity(circle("Accent circle", -240.0, -220.0, 700.0, l.glow[0].0), l.glow[0].1));
        scene.elements.push(opacity(circle("Teal circle", 700.0, 1560.0, 640.0, l.glow[1].0), l.glow[1].1));
    };
    let photo_box = if l.photo_first { rect(180.0, 290.0, 720.0, 720.0) } else { rect(180.0, 520.0, 720.0, 720.0) };
    let title_box = if l.photo_first { rect(90.0, 1040.0, 900.0, 190.0) } else { rect(90.0, 300.0, 900.0, 200.0) };
    let timer_box = if l.photo_first { rect(378.0, 1285.0, 324.0, 324.0) } else { rect(378.0, 1305.0, 324.0, 324.0) };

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
    }
}

fn gradient(angle: f32, from: u32, mid: Option<u32>, to: u32) -> Background {
    let mut stops = vec![GradientStop { offset: 0.0, color: Color::hex(from) }];
    if let Some(m) = mid {
        stops.push(GradientStop { offset: 0.5, color: Color::hex(m) });
    }
    stops.push(GradientStop { offset: 1.0, color: Color::hex(to) });
    Background { fill: Fill::LinearGradient { angle, stops }, image: None }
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
        photo_first: false,
        label: Some("WORD OF THE DAY"),
        pill_fill: white,
        pill_text: Color::hex(0x6A2BD9),
        glow: [(Color::hex(0xFFD93D), 0.28), (Color::hex(0xFFFFFF), 0.14)],
    })
}

#[must_use]
pub fn ocean_deep() -> Template {
    let aqua = Color::hex(0x5EEAD4);
    build_look(Look {
        id: OCEAN_DEEP,
        name: "Ocean Deep",
        description: "Deep-sea blues, photo on top with the title below, and a big aqua countdown number.",
        background: gradient(170.0, 0x03234A, None, 0x0A6C8F),
        text: Color::WHITE,
        accent: aqua,
        heading: FontSpec::new("Fredoka", 700),
        body: FontSpec::new("Nunito", 800),
        photo_radius: 90.0,
        photo_stroke: Some(Stroke { color: aqua, width: 8.0 }),
        timer: TimerPreset::BigNumber,
        timer_primary: aqua,
        timer_track: Color::hex(0x0B4A6B),
        timer_text: Color::hex(0x03234A),
        timer_fill: Some(aqua),
        photo_first: true,
        label: None,
        pill_fill: aqua,
        pill_text: Color::hex(0x03234A),
        glow: [(aqua, 0.18), (Color::hex(0x38BDF8), 0.2)],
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
        photo_first: false,
        label: Some("VOCABULARY"),
        pill_fill: gold,
        pill_text: Color::hex(0x0A0A0A),
        glow: [(gold, 0.10), (gold, 0.07)],
    })
}

// ─── Polaroid ───────────────────────────────────────────────────────────────

#[must_use]
pub fn polaroid() -> Template {
    let ink = Color::hex(0x3D2B1F);
    let tomato = Color::hex(0xE4572E);
    let mustard = Color::hex(0xF4B942);
    let teal = Color::hex(0x2A9D8F);
    let kraft = Color::hex(0xF3E9D8);
    let heading = FontSpec::new("Fredoka", 700);
    let body = FontSpec::new("Nunito", 800);
    let bg = Background::solid(kraft);
    let deco = |scene: &mut Scene| {
        scene.elements.push(opacity(circle("Accent circle", -200.0, -170.0, 560.0, mustard), 0.4));
        scene.elements.push(opacity(circle("Teal circle", 740.0, 1560.0, 560.0, teal), 0.22));
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    deco(&mut question);
    question.elements.push(text("Title", "What is this called?", style(&heading, 84.0, ink), rect(90.0, 295.0, 900.0, 190.0)).with_animation(slide_up(0, 300, 24.0)));
    let lift = Shadow { color: ink.with_alpha(0x40), offset: Vec2::new(0.0, 22.0), blur: 40.0 };
    question.elements.push(rotated(card("Photo card", rect(190.0, 500.0, 700.0, 760.0), Color::WHITE, 14.0, Some(lift)), -3.0).with_animation(scale_in(0, 350, 0.94)));
    question.elements.push(rotated(image_slot("Photo", rect(240.0, 530.0, 600.0, 600.0), 6.0, None), -3.0).with_animation(scale_in(0, 350, 0.94)));
    question.elements.push(rotated(shape("Photo tape", ShapeKind::Rectangle, rect(440.0, 468.0, 200.0, 56.0), Some(Fill::solid(mustard.with_alpha(0xD0))), None, 4.0), 3.0));
    let mut stamp = timer_style(Color::WHITE, ink.with_alpha(0x40), Color::WHITE, &heading);
    stamp.background = Some(Fill::solid(tomato));
    stamp.font_scale = 0.6;
    question.elements.push(timer("Timer", rect(378.0, 1295.0, 324.0, 324.0), TimerPreset::BigNumber, COUNTDOWN_MS, stamp).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    answer.elements.push(text("Word", "{{word}}", style(&heading, 120.0, ink), rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 14.0), Some(Fill::solid(mustard)), None, 7.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, Color::WHITE), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(teal), 50.0, 16.0).with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    deco(&mut outro);
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 92.0, ink), rect(90.0, 520.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(
        panel_text("Call to action", "Follow for a new word every day", style(&body, 42.0, Color::WHITE), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(tomato), 65.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
    );

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: POLAROID.to_owned(),
        name: "Polaroid".to_owned(),
        description: "Kraft paper, a slightly tilted taped instant photo and a tomato-red stamp countdown.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: kraft, text: ink, accent: tomato, secondary: teal, heading_font: heading, body_font: body },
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

fn glow(name: &str, x: f32, y: f32, d: f32, color: Color, strength: u8) -> wordpop_core::Element {
    shape(
        name,
        ShapeKind::Ellipse,
        rect(x, y, d, d),
        Some(Fill::RadialGradient {
            stops: vec![GradientStop { offset: 0.0, color: color.with_alpha(strength) }, GradientStop { offset: 1.0, color: color.with_alpha(0) }],
        }),
        None,
        0.0,
    )
}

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
