//! Designs built around an art style rather than a colour scheme: Pixel Quest (8-bit game),
//! Paper Cut (layered craft paper) and Comic Pop (ink and halftone).
//!
//! Everything is drawn from rectangles, ellipses and text, so the designs stay editable, scale to any
//! canvas and render identically in the preview and the export. Pieces that belong to the photo are
//! named `Photo card` / `Photo tape` (they follow it, and hide with it); background decoration uses the
//! names the "Decorations" switch knows (`Accent circle`, `Teal circle`, `Confetti`).

use wordpop_core::{
    Background, Canvas, Color, Direction, Element, ElementKind, Fill, FontSpec, Scene, Shadow, ShapeKind, Stroke,
    TEMPLATE_FORMAT_VERSION, Template, Theme, TimerPreset, Vec2,
};

use super::common::*;
use super::kit::*;

// ─── Helpers ────────────────────────────────────────────────────────────────

fn block(name: &str, x: f32, y: f32, w: f32, h: f32, color: Color) -> Element {
    shape(name, ShapeKind::Rectangle, rect(x, y, w, h), Some(Fill::solid(color)), None, 0.0)
}

/// Draws a small picture from rows of characters; each character maps to a colour, `.` is empty.
/// Runs of one colour become one rectangle.
fn bitmap(scene: &mut Scene, name: &str, x: f32, y: f32, px: f32, rows: &[&str], palette: &[(char, Color)]) {
    for (r, row) in rows.iter().enumerate() {
        let cells: Vec<char> = row.chars().collect();
        let mut c = 0;
        while c < cells.len() {
            let ch = cells[c];
            let Some(&(_, color)) = palette.iter().find(|(k, _)| *k == ch) else {
                c += 1;
                continue;
            };
            let start = c;
            while c < cells.len() && cells[c] == ch {
                c += 1;
            }
            scene.elements.push(block(name, x + start as f32 * px, y + r as f32 * px, (c - start) as f32 * px, px, color));
        }
    }
}

/// A rectangle with its four corners notched by `n`: the outline of a chunky pixel panel.
fn notched(scene: &mut Scene, name: &str, x: f32, y: f32, w: f32, h: f32, n: f32, color: Color, alpha: f32) {
    for (rx, ry, rw, rh) in [(x + n, y, w - 2.0 * n, h), (x, y + n, w, h - 2.0 * n)] {
        scene.elements.push(opacity(block(name, rx, ry, rw, rh, color), alpha));
    }
}

/// A flat paper shape with a soft drop shadow.
fn paper(name: &str, kind: ShapeKind, t: wordpop_core::Transform, color: Color, shadow: bool) -> Element {
    let mut el = shape(name, kind, t, Some(Fill::solid(color)), None, 0.0);
    if let ElementKind::Shape(s) = &mut el.content
        && shadow
    {
        s.shadow = Some(Shadow { color: Color::hex(0x3A1F0F).with_alpha(0x40), offset: Vec2::new(0.0, 14.0), blur: 26.0 });
    }
    el
}

fn hard_shadow(color: Color, d: f32) -> Option<Shadow> {
    Some(Shadow { color, offset: Vec2::new(d, d), blur: 0.0 })
}

// ─── Pixel Quest ────────────────────────────────────────────────────────────

#[must_use]
pub fn pixel_quest() -> Template {
    let ink = Color::hex(0x0B0720);
    let night = Color::hex(0x1B1035);
    let gold = Color::hex(0xFFD23F);
    let pink = Color::hex(0xFF4D8D);
    let lime = Color::hex(0x7CFC5B);
    let cream = Color::hex(0xFFF4D6);
    let heading = FontSpec::new("Press Start 2P", 400);
    let body = FontSpec::new("Poppins", 800);
    let bg = gradient(180.0, 0x2B1466, None, 0x0E0624);

    let heart = ["..XX.XX..", ".XXXXXXX.", ".XWXXXXX.", ".XXXXXXX.", "..XXXXX..", "...XXX...", "....X...."];
    let heart_pal = [('X', Color::hex(0xFF3B5C)), ('W', Color::hex(0xFFB8C6))];
    let trophy = [
        "XXXXXXXXXX", "XWXXXXXXXX", "XWXXXXXXXX", ".XXXXXXXX.", "..XXXXXX..", "...XXXX...", "....XX....", "....XX....", "...XXXX...", "..XXXXXX..",
    ];
    let trophy_pal = [('X', gold), ('W', Color::hex(0xFFF3B0))];

    // Starry sky, far mountains and a grass-topped ground: the same on every screen.
    let world = |scene: &mut Scene, with_hearts: bool| {
        let star = |s: &mut Scene, x: f32, y: f32, d: f32, a: f32| s.elements.push(opacity(block("Confetti", x, y, d, d, Color::WHITE), a));
        for (x, y, d, a) in [
            (60.0, 120.0, 12.0, 0.9), (300.0, 70.0, 12.0, 0.6), (520.0, 130.0, 12.0, 0.8), (700.0, 60.0, 12.0, 0.7), (960.0, 150.0, 12.0, 0.9),
            (150.0, 520.0, 12.0, 0.5), (990.0, 460.0, 12.0, 0.6), (40.0, 900.0, 12.0, 0.7), (1020.0, 860.0, 12.0, 0.5), (80.0, 1240.0, 12.0, 0.6),
            (1000.0, 1200.0, 12.0, 0.8), (230.0, 1380.0, 12.0, 0.5), (860.0, 1340.0, 12.0, 0.6), (30.0, 1500.0, 12.0, 0.7),
            (110.0, 330.0, 24.0, 0.35), (940.0, 330.0, 24.0, 0.35), (60.0, 1120.0, 24.0, 0.3), (980.0, 1020.0, 24.0, 0.3),
        ] {
            star(scene, x, y, d, a);
        }
        // Pixel clouds that drift across the sky.
        let cloud = ["...XXX......", "..XXXXXX.XX.", ".XXXXXXXXXXX", "XXXXXXXXXXXX"];
        for (x, y) in [(640.0, 70.0), (60.0, 140.0), (790.0, 1330.0)] {
            bitmap(scene, "Cloud", x, y, 12.0, &cloud, &[('X', Color::hex(0x6C4FC4))]);
        }
        // Far mountains in three steps.
        let hill = Color::hex(0x3A2380);
        for (x, y, w) in [(0.0, 1690.0, 260.0), (260.0, 1650.0, 190.0), (450.0, 1610.0, 180.0), (630.0, 1650.0, 190.0), (820.0, 1690.0, 260.0)] {
            scene.elements.push(block("Teal circle", x, y, w, 1920.0 - y, hill));
        }
        // Ground: grass with a ragged top edge over layered dirt.
        scene.elements.push(block("Teal circle", 0.0, 1760.0, 1080.0, 160.0, Color::hex(0x8A4B24)));
        scene.elements.push(block("Teal circle", 0.0, 1850.0, 1080.0, 70.0, Color::hex(0x6B3719)));
        scene.elements.push(block("Teal circle", 0.0, 1740.0, 1080.0, 40.0, Color::hex(0x3FCB4C)));
        for i in 0..23 {
            let x = i as f32 * 48.0;
            scene.elements.push(block("Teal circle", x, 1716.0, 24.0, 24.0, Color::hex(0x3FCB4C)));
            scene.elements.push(block("Teal circle", x + 24.0, 1780.0, 24.0, 12.0, Color::hex(0x2FA83C)));
            if i % 3 == 0 {
                scene.elements.push(block("Teal circle", x + 12.0, 1815.0, 24.0, 24.0, Color::hex(0xA8622E)));
            }
        }
        if with_hearts {
            for i in 0..3 {
                bitmap(scene, "Divider", 432.0 + i as f32 * 80.0, 1652.0, 8.0, &heart, &heart_pal);
            }
        }
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    world(&mut question, true);
    let mut label = style(&heading, 26.0, gold);
    label.letter_spacing = 2.0;
    question.elements.push(text("Label", "LEVEL 01", label, rect(250.0, 225.0, 580.0, 56.0)).with_animation(fade_in(0, 250)));
    let mut title = style(&heading, 54.0, Color::WHITE);
    title.line_height = 1.4;
    title.shadow = hard_shadow(pink, 6.0);
    question.elements.push(text("Title", "WHAT IS THIS CALLED?", title, rect(60.0, 285.0, 960.0, 170.0)).with_animation(slide_up(0, 300, 24.0)));
    // Photo frame: a gold pixel frame with a hard shadow, notched at the corners.
    let grow = scale_in(0, 350, 0.94);
    let frame = |scene: &mut Scene| {
        let before = scene.elements.len();
        notched(scene, "Photo card", 168.0, 508.0, 768.0, 768.0, 24.0, Color::BLACK, 0.4);
        notched(scene, "Photo card", 144.0, 484.0, 768.0, 768.0, 24.0, gold, 1.0);
        notched(scene, "Photo card", 156.0, 496.0, 744.0, 744.0, 12.0, ink, 1.0);
        for (x, y) in [(168.0, 508.0), (864.0, 508.0), (168.0, 1204.0), (864.0, 1204.0)] {
            scene.elements.push(block("Photo tape", x, y, 24.0, 24.0, gold));
        }
        for el in &mut scene.elements[before..] {
            el.animations.push(grow.clone());
        }
    };
    frame(&mut question);
    question.elements.push(image_slot("Photo", rect(168.0, 496.0, 720.0, 720.0), 0.0, None).with_animation(grow.clone()));
    let mut ring = timer_style(lime, Color::hex(0x2E2060), Color::WHITE, &heading);
    ring.background = Some(Fill::solid(ink));
    ring.thickness = 34.0;
    ring.segments = 8;
    ring.font_scale = 0.3;
    question.elements.push(timer("Timer", rect(378.0, 1295.0, 324.0, 324.0), TimerPreset::Segmented, COUNTDOWN_MS, ring).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    let mut word = style(&heading, 72.0, gold);
    word.shadow = hard_shadow(ink, 6.0);
    answer.elements.push(text("Word", "{{word}}", word, rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 12.0), Some(Fill::solid(pink)), None, 0.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(with_panel_stroke(
        panel_text("Pronunciation", "{{pronunciation}}", style(&body, 52.0, ink), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(gold), 0.0, 16.0).with_animation(fade_in(120, 250)),
        Stroke { color: ink, width: 6.0 },
    ));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    world(&mut outro, false);
    bitmap(&mut outro, "Divider", 480.0, 330.0, 12.0, &trophy, &trophy_pal);
    let mut head = style(&heading, 54.0, Color::WHITE);
    head.line_height = 1.5;
    head.shadow = hard_shadow(pink, 6.0);
    outro.elements.push(text("Headline", "HOW MANY DID YOU GET RIGHT?", head, rect(60.0, 520.0, 960.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(with_panel_stroke(
        panel_text("Call to action", "Follow for a new word every day", style(&body, 40.0, ink), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(lime), 0.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
        Stroke { color: ink, width: 6.0 },
    ));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: PIXEL_QUEST.to_owned(),
        name: "Pixel Quest".to_owned(),
        description: "8-bit adventure: starry night, a grass-and-dirt world, a gold pixel frame, hearts and a retro font.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: night, text: cream, accent: gold, secondary: pink, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Paper Cut ──────────────────────────────────────────────────────────────

#[must_use]
pub fn paper_cut() -> Template {
    let navy = Color::hex(0x264653);
    let teal = Color::hex(0x2A9D8F);
    let deep = Color::hex(0x1F7A7A);
    let mustard = Color::hex(0xE9C46A);
    let coral = Color::hex(0xE76F51);
    let cream = Color::hex(0xFFF3E0);
    let heading = FontSpec::new("Fredoka", 700);
    let body = FontSpec::new("Nunito", 800);
    let bg = gradient(180.0, 0xFFF3E0, None, 0xFFD9B0);

    // Layers of cut paper: two arches along the top, three hills along the bottom, a few scraps.
    let layers = |scene: &mut Scene| {
        for (x, y) in [(10.0, 1215.0), (780.0, 1300.0)] {
            for (dx, dy, w, h) in [(0.0, 34.0, 150.0, 58.0), (45.0, 0.0, 120.0, 84.0), (110.0, 30.0, 150.0, 60.0)] {
                scene.elements.push(paper("Cloud", ShapeKind::Ellipse, rect(x + dx, y + dy, w, h), Color::WHITE, true));
            }
        }
        scene.elements.push(paper("Accent circle", ShapeKind::Ellipse, rect(-620.0, -430.0, 2320.0, 1030.0), mustard, true));
        scene.elements.push(paper("Accent circle", ShapeKind::Ellipse, rect(-560.0, -480.0, 2200.0, 1000.0), teal, true));
        scene.elements.push(paper("Teal circle", ShapeKind::Ellipse, rect(-420.0, 1660.0, 1250.0, 700.0), teal, true));
        scene.elements.push(paper("Teal circle", ShapeKind::Ellipse, rect(260.0, 1710.0, 1300.0, 700.0), deep, true));
        scene.elements.push(paper("Teal circle", ShapeKind::Ellipse, rect(-300.0, 1800.0, 1700.0, 700.0), navy, true));
        for (x, y, d, c) in [
            (70.0, 1330.0, 70.0, coral), (950.0, 1250.0, 56.0, mustard), (140.0, 1520.0, 44.0, teal), (900.0, 1500.0, 70.0, coral), (990.0, 1380.0, 36.0, navy),
        ] {
            scene.elements.push(paper("Confetti", ShapeKind::Ellipse, rect(x, y, d, d), c, true));
        }
        for (x, y, w, h, r, c) in [(40.0, 1180.0, 90.0, 28.0, -28.0, coral), (930.0, 1090.0, 90.0, 28.0, 32.0, teal), (60.0, 1440.0, 70.0, 22.0, 40.0, mustard), (950.0, 1600.0, 80.0, 24.0, -35.0, navy)] {
            scene.elements.push(rotated(paper("Confetti", ShapeKind::Rectangle, rect(x, y, w, h), c, true), r));
        }
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    layers(&mut question);
    let mut label = style(&body, 30.0, mustard);
    label.letter_spacing = 8.0;
    question.elements.push(text("Label", "WORD OF THE DAY", label, rect(140.0, 225.0, 800.0, 56.0)).with_animation(fade_in(0, 250)));
    question.elements.push(text("Title", "What is this called?", style(&heading, 88.0, cream), rect(90.0, 295.0, 900.0, 190.0)).with_animation(slide_up(0, 300, 24.0)));
    let grow = scale_in(0, 350, 0.94);
    question.elements.push(paper("Photo card", ShapeKind::Ellipse, rect(130.0, 500.0, 820.0, 820.0), coral, true).with_animation(grow.clone()));
    question.elements.push(paper("Photo card", ShapeKind::Ellipse, rect(160.0, 530.0, 760.0, 760.0), cream, true).with_animation(grow.clone()));
    question.elements.push(paper("Photo tape", ShapeKind::Ellipse, rect(840.0, 520.0, 110.0, 110.0), mustard, true));
    question.elements.push(rotated(paper("Photo tape", ShapeKind::Rectangle, rect(100.0, 640.0, 140.0, 36.0), teal, true), -38.0));
    question.elements.push(image_slot("Photo", rect(190.0, 560.0, 700.0, 700.0), 350.0, None).with_animation(grow));
    let mut ring = timer_style(coral, Color::hex(0xEBD9BE), navy, &heading);
    ring.background = Some(Fill::solid(cream));
    ring.thickness = 26.0;
    ring.font_scale = 0.46;
    question.elements.push(timer("Timer", rect(378.0, 1320.0, 324.0, 324.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    answer.elements.push(text("Word", "{{word}}", style(&heading, 124.0, navy), rect(60.0, 860.0, 960.0, 170.0)).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 14.0), Some(Fill::solid(coral)), None, 7.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, Color::WHITE), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(coral), 50.0, 16.0).with_animation(fade_in(120, 250)));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    layers(&mut outro);
    outro.elements.push(text("Headline", "How many did you get right?", style(&heading, 96.0, navy), rect(90.0, 600.0, 900.0, 360.0)).with_animation(pop(100, 450)));
    outro.elements.push(panel_text("Call to action", "Follow for a new word every day", style(&body, 42.0, Color::WHITE), rect(150.0, 1010.0, 780.0, 130.0), Fill::solid(teal), 65.0, 24.0).with_animation(slide_up(350, 400, 50.0)));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: PAPER_CUT.to_owned(),
        name: "Paper Cut".to_owned(),
        description: "Layered cut paper: teal and mustard arches, a round photo on a coral disc, soft paper shadows and scraps.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: cream, text: navy, accent: coral, secondary: teal, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}

// ─── Comic Pop ──────────────────────────────────────────────────────────────

#[must_use]
pub fn comic_pop() -> Template {
    let ink = Color::hex(0x111111);
    let yellow = Color::hex(0xFFE14D);
    let red = Color::hex(0xFF3B3B);
    let blue = Color::hex(0x2E86FF);
    let orange = Color::hex(0xFF9F1C);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 800);
    let bg = Background::solid(yellow);

    // Halftone dots fading away from a corner, rays from the centre and the page border.
    let page = |scene: &mut Scene| {
        for i in 0..14 {
            let a = i as f32 * 13.0;
            scene.elements.push(rotated(opacity(block("Accent circle", -300.0, 864.0, 1680.0, 12.0, orange), 0.45), a));
        }
        for (cx, cy, sx, sy) in [(0.0, 0.0, 1.0, 1.0), (1080.0, 1920.0, -1.0, -1.0)] {
            for gx in 0..9 {
                for gy in 0..9 {
                    let d = 34.0 - (gx + gy) as f32 * 2.1;
                    if d < 7.0 {
                        continue;
                    }
                    let x = cx + sx * (30.0 + gx as f32 * 48.0 + if gy % 2 == 1 { 24.0 } else { 0.0 });
                    let y = cy + sy * (30.0 + gy as f32 * 48.0);
                    scene.elements.push(circle("Confetti", x - d / 2.0, y - d / 2.0, d, orange));
                }
            }
        }
        for (x, y, w, h) in [(0.0, 0.0, 1080.0, 14.0), (0.0, 1906.0, 1080.0, 14.0), (0.0, 0.0, 14.0, 1920.0), (1066.0, 0.0, 14.0, 1920.0)] {
            scene.elements.push(block("Teal circle", x, y, w, h, ink));
        }
    };
    let lettering = |size: f32, fill: Color, drop: f32| {
        let mut s = style(&heading, size, fill);
        s.outline = Some(Stroke { color: ink, width: 7.0 });
        s.letter_spacing = 3.0;
        s.shadow = hard_shadow(ink, drop);
        s
    };

    let mut question = Scene::new("Question", QUESTION_MS, bg.clone());
    page(&mut question);
    let mut label = style(&heading, 34.0, ink);
    label.letter_spacing = 6.0;
    question.elements.push(text("Label", "POP QUIZ!", label, rect(250.0, 225.0, 580.0, 56.0)).with_animation(fade_in(0, 250)));
    question.elements.push(upper(text("Title", "What is this called?", lettering(84.0, Color::WHITE, 8.0), rect(70.0, 295.0, 940.0, 190.0))).with_animation(slide_up(0, 300, 24.0)));
    let grow = scale_in(0, 350, 0.94);
    question.elements.push(rotated(block("Photo card", 190.0, 540.0, 720.0, 720.0, ink), -2.0).with_animation(grow.clone()));
    question.elements.push(rotated(block("Photo card", 168.0, 518.0, 720.0, 720.0, Color::WHITE), -2.0).with_animation(grow.clone()));
    let mut caption = shape("Photo tape", ShapeKind::Rectangle, rect(120.0, 470.0, 210.0, 70.0), Some(Fill::solid(red)), Some(Stroke { color: ink, width: 7.0 }), 0.0);
    caption.transform.rotation = -8.0;
    question.elements.push(caption);
    question.elements.push(rotated(image_slot("Photo", rect(186.0, 536.0, 684.0, 684.0), 0.0, Some(Stroke { color: ink, width: 10.0 })), -2.0).with_animation(grow));
    let mut ring = timer_style(red, ink.with_alpha(0x22), ink, &heading);
    ring.background = Some(Fill::solid(Color::WHITE));
    ring.thickness = 28.0;
    ring.font_scale = 0.5;
    question.elements.push(timer("Timer", rect(378.0, 1295.0, 324.0, 324.0), TimerPreset::ProgressRing, COUNTDOWN_MS, ring).with_timing(TIMER_START_MS, None).with_animation(pop(0, 350)));

    let mut answer = Scene::new("Answer", ANSWER_MS, bg.clone());
    answer.audio.push(reveal_sound());
    answer.elements.push(upper(text("Word", "{{word}}", lettering(116.0, Color::WHITE, 10.0), rect(60.0, 860.0, 960.0, 170.0))).with_animation(pop(0, 350)));
    answer.elements.push(shape("Underline", ShapeKind::Rectangle, rect(390.0, 1034.0, 300.0, 14.0), Some(Fill::solid(ink)), None, 0.0).with_animation(reveal(150, 300, Direction::Right)));
    answer.elements.push(with_panel_stroke(
        panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, Color::WHITE), rect(270.0, 1075.0, 540.0, 100.0), Fill::solid(blue), 14.0, 16.0).with_animation(fade_in(120, 250)),
        Stroke { color: ink, width: 7.0 },
    ));

    let mut outro = Scene::new("Complete", OUTRO_MS, bg);
    outro.transition_in = crossfade(300);
    outro.audio.push(whoosh());
    page(&mut outro);
    outro.elements.push(upper(text("Headline", "How many did you get right?", lettering(84.0, Color::WHITE, 8.0), rect(70.0, 520.0, 940.0, 360.0))).with_animation(pop(100, 450)));
    outro.elements.push(with_panel_stroke(
        panel_text("Call to action", "Follow for a new word every day", style(&heading, 40.0, Color::WHITE), rect(150.0, 930.0, 780.0, 130.0), Fill::solid(red), 14.0, 24.0).with_animation(slide_up(350, 400, 50.0)),
        Stroke { color: ink, width: 7.0 },
    ));

    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: COMIC_POP.to_owned(),
        name: "Comic Pop".to_owned(),
        description: "Comic-book page: halftone dots, burst lines, thick ink outlines, hard shadows and lettering.".to_owned(),
        builtin: true,
        canvas: Canvas::VERTICAL_HD,
        theme: Theme { background: yellow, text: ink, accent: red, secondary: blue, heading_font: heading, body_font: body },
        intro: Vec::new(),
        item: vec![question, answer],
        outro: vec![outro],
        music: Vec::new(),
        sample: sample(),
    }
}
