//! Art-style designs, part two: Ukiyo-e, Anime, Isometric and Claymation.

use wordpop_core::{Color, Fill, FontSpec, Scene, Shadow, Template, Theme, TimerPreset, Vec2};

use super::common::*;
use super::kit::*;
use super::styles::*;

// ─── Ukiyo-e ────────────────────────────────────────────────────────────────

#[must_use]
pub fn ukiyo_e() -> Template {
    let (ink, washi, cream) = (c(0x1A1A1F), c(0xF1E6CB), c(0xF7EEDA));
    let (indigo, wave, red, snow) = (0x1D3B6E, 0x2F5C9E, c(0xC8372D), Color::WHITE);
    let heading = FontSpec::new("Poppins", 700);
    let body = FontSpec::new("Inter", 700);
    let bg = gradient(180.0, 0xF3E9CF, None, 0xE4D2A6);

    // A five-petalled blossom.
    let blossom = |s: &mut Scene, cx: f32, cy: f32, r: f32| {
        for k in 0..5 {
            let a = (k as f32 * 72.0 - 90.0).to_radians();
            s.elements.push(rotated(oval("Divider", cx + r * a.cos(), cy + r * a.sin(), r * 0.78, r * 0.55, ca(0xF4B3C6, 95)), k as f32 * 72.0 - 90.0));
        }
        s.elements.push(disc("Divider", cx, cy, r * 0.26, c(0xC8372D)));
    };
    let world = move |s: &mut Scene, stage: Stage| {
        // The pattern of waves along the top edge, and the rising sun.
        for (row, y) in [0.0_f32, 62.0].into_iter().enumerate() {
            for i in 0..8 {
                let x = i as f32 * 150.0 + if row == 1 { 75.0 } else { 0.0 };
                for r in [75.0, 56.0, 38.0] {
                    s.elements.push(ring("Divider", x, y, r, ca(indigo, 30), 3.0));
                }
            }
        }
        s.elements.push(disc("Accent circle", 940.0, 170.0, 78.0, ca(0xC8372D, 92)));
        // Fuji above the mist.
        s.elements.push(poly_solid("Teal circle", &[(60.0, 1810.0), (500.0, 1566.0), (600.0, 1566.0), (1020.0, 1810.0)], ca(0x7C93B3, 90)));
        s.elements.push(poly_solid("Teal circle", &[(500.0, 1566.0), (600.0, 1566.0), (622.0, 1600.0), (586.0, 1588.0), (562.0, 1618.0), (538.0, 1590.0), (508.0, 1606.0)], snow));
        s.elements.push(oval("Cloud", 250.0, 1668.0, 330.0, 26.0, ca(0xF1E6CB, 78)));
        s.elements.push(oval("Cloud", 820.0, 1742.0, 330.0, 24.0, ca(0xF1E6CB, 72)));
        // The great wave, its claws of foam, and a lighter swell in front.
        s.elements.push(poly_solid("Teal circle", &[(0.0, 1920.0), (0.0, 1744.0), (90.0, 1692.0), (210.0, 1652.0), (300.0, 1602.0), (318.0, 1546.0), (372.0, 1520.0), (440.0, 1548.0), (468.0, 1622.0), (540.0, 1692.0), (690.0, 1724.0), (850.0, 1698.0), (980.0, 1714.0), (1080.0, 1692.0), (1080.0, 1920.0)], c(indigo)));
        s.elements.push(poly_solid("Teal circle", &[(0.0, 1810.0), (130.0, 1768.0), (270.0, 1752.0), (390.0, 1710.0), (470.0, 1700.0), (530.0, 1752.0), (700.0, 1800.0), (900.0, 1776.0), (1080.0, 1800.0), (1080.0, 1920.0), (0.0, 1920.0)], c(wave)));
        for pts in [
            [(318.0, 1546.0), (292.0, 1498.0), (338.0, 1520.0)],
            [(344.0, 1530.0), (342.0, 1474.0), (380.0, 1516.0)],
            [(372.0, 1520.0), (398.0, 1478.0), (414.0, 1528.0)],
            [(404.0, 1532.0), (440.0, 1496.0), (444.0, 1550.0)],
        ] {
            s.elements.push(poly_solid("Teal circle", &pts, snow));
        }
        for (x, y, r) in [(300.0, 1470.0, 9.0), (336.0, 1448.0, 7.0), (380.0, 1452.0, 10.0), (430.0, 1470.0, 7.0), (276.0, 1508.0, 6.0), (462.0, 1510.0, 8.0), (140.0, 1700.0, 8.0), (610.0, 1706.0, 7.0), (800.0, 1690.0, 9.0), (990.0, 1704.0, 7.0)] {
            s.elements.push(disc("Confetti", x, y, r, snow));
        }
        // A seal in the corner and a flowering branch.
        s.elements.push(slab("Divider", 936.0, 1470.0, 84.0, 84.0, red));
        s.elements.push(slab("Divider", 952.0, 1486.0, 52.0, 8.0, cream));
        s.elements.push(slab("Divider", 952.0, 1508.0, 8.0, 30.0, cream));
        s.elements.push(slab("Divider", 976.0, 1508.0, 28.0, 8.0, cream));
        s.elements.push(bar("Divider", (0.0, 720.0), (150.0, 560.0), 9.0, c(0x5A3A26)));
        s.elements.push(bar("Divider", (70.0, 646.0), (140.0, 720.0), 6.0, c(0x5A3A26)));
        blossom(s, 40.0, 690.0, 22.0);
        blossom(s, 116.0, 596.0, 24.0);
        blossom(s, 150.0, 722.0, 18.0);
        // Petals drifting by.
        if stage != Stage::Answer {
            for (i, (x, y)) in [(520.0, 560.0), (940.0, 700.0), (60.0, 1040.0), (880.0, 1180.0), (300.0, 1400.0), (700.0, 1340.0), (990.0, 1000.0), (140.0, 1280.0), (600.0, 460.0), (860.0, 420.0)].into_iter().enumerate() {
                s.elements.push(rotated(oval("Petal", x, y, 15.0, 8.0, ca(0xF4B3C6, 92)), 25.0 * i as f32));
            }
        }
    };
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            s.elements.push(slab("Photo card", 150.0, 480.0, 780.0, 780.0, c(indigo)));
            s.elements.push(slab("Photo card", 164.0, 494.0, 752.0, 752.0, cream));
            s.elements.push(shape("Photo card", wordpop_core::ShapeKind::Rectangle, rect(172.0, 502.0, 736.0, 736.0), None, line_of(red, 5.0), 0.0));
        }
    };

    let mut label = style(&body, 26.0, c(indigo));
    label.letter_spacing = 7.0;
    let mut word = style(&heading, 118.0, c(indigo));
    word.outline = line_of(washi, 8.0);
    let mut head = style(&heading, 88.0, c(indigo));
    head.outline = line_of(washi, 8.0);
    let mut dial = timer_style(red, ca(indigo, 18), c(indigo), &heading);
    dial.background = Some(Fill::solid(cream));
    dial.thickness = 22.0;
    dial.font_scale = 0.46;
    let boxed = |el: wordpop_core::Element, w: f32| with_panel_stroke(el, wordpop_core::Stroke { color: ink, width: w });

    build(Art {
        id: UKIYO_E,
        name: "Ukiyo-e",
        description: "A Japanese woodblock print: washi paper, the great wave with foam claws, Mt Fuji, blossom and a red seal.",
        bg,
        theme: Theme { background: washi, text: c(indigo), accent: red, secondary: c(wave), heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "THE FLOATING WORLD", label, label_box())),
        title: boxed(panel_text("Title", "What is this called?", style(&heading, 68.0, cream), rect(110.0, 300.0, 860.0, 170.0), Fill::solid(red), 6.0, 22.0), 5.0),
        photo: image_slot("Photo", photo_box(), 0.0, line_of(ink, 4.0)),
        timer: timer("Timer", timer_box(), TimerPreset::ProgressRing, COUNTDOWN_MS, dial),
        word: text("Word", "{{word}}", word, word_box()),
        underline: Some(shape("Underline", wordpop_core::ShapeKind::Rectangle, underline_box(), Some(Fill::solid(red)), None, 0.0)),
        pron: boxed(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, cream), pron_box(), Fill::solid(red), 8.0, 16.0), 4.0),
        headline: text("Headline", "How many did you get right?", head, headline_box()),
        cta: boxed(panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, cream), cta_box(), Fill::solid(red), 8.0, 24.0), 4.0),
    })
}

// ─── Anime ──────────────────────────────────────────────────────────────────

#[must_use]
pub fn anime() -> Template {
    let (blue, pink, white) = (c(0x2B63D9), c(0xFF5FA8), Color::WHITE);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Nunito", 800);
    let bg = gradient(175.0, 0x3E8DF0, Some(0x9AD6FF), 0xFFCDE6);

    // A towering cumulus: puffs of white over a pale blue underside.
    let cloud = |s: &mut Scene, x: f32, y: f32, k: f32| {
        for (dx, dy, rx, ry) in [(80.0, 34.0, 120.0, 38.0), (150.0, 40.0, 120.0, 34.0)] {
            s.elements.push(oval("Cloud", x + dx * k, y + dy * k, rx * k, ry * k, c(0xBFE0FF)));
        }
        for (dx, dy, rx, ry) in [(60.0, 12.0, 70.0, 44.0), (130.0, -20.0, 74.0, 60.0), (210.0, 6.0, 78.0, 46.0), (150.0, 20.0, 150.0, 36.0)] {
            s.elements.push(oval("Cloud", x + dx * k, y + dy * k, rx * k, ry * k, ca(0xFFFFFF, 96)));
        }
    };
    let world = move |s: &mut Scene, stage: Stage| {
        s.elements.push(glow("Accent circle", 280.0, -120.0, 1200.0, white, 0x9C));
        // Rays of light fanning from the top right.
        for i in 0..6 {
            let a1 = (96.0 + i as f32 * 11.0).to_radians();
            let a2 = a1 + 4.0_f32.to_radians();
            let l = 2000.0;
            s.elements.push(poly_solid("Accent circle", &[(820.0, 120.0), (820.0 + l * a1.cos(), 120.0 + l * a1.sin()), (820.0 + l * a2.cos(), 120.0 + l * a2.sin())], ca(0xFFFFFF, 11)));
        }
        // The city at the bottom, windows lit.
        for i in 0..12 {
            let h = 110.0 + ((i * 53) % 140) as f32;
            let x = i as f32 * 90.0;
            s.elements.push(slab("Teal circle", x, 1920.0 - h, 88.0, h, ca(0x3A2D6B, 94)));
            for w in 0..6 {
                if (i + w * 3) % 3 != 0 {
                    s.elements.push(slab("Teal circle", x + 12.0 + (w % 2) as f32 * 40.0, 1920.0 - h + 16.0 + (w / 2) as f32 * 34.0, 22.0, 16.0, c(0xFFE98A)));
                }
            }
        }
        cloud(s, -90.0, 1180.0, 1.3);
        cloud(s, 760.0, 1120.0, 1.1);
        cloud(s, -40.0, 1620.0, 1.7);
        cloud(s, 640.0, 1650.0, 1.6);
        // Out-of-focus lights, sparkles and cherry petals.
        for (x, y, r, hex) in [(60.0, 830.0, 44.0, 0xFFFFFF_u32), (1010.0, 880.0, 56.0, 0xFFB8DC), (990.0, 1300.0, 40.0, 0xFFFFFF), (90.0, 1020.0, 30.0, 0xFFE98A)] {
            s.elements.push(disc("Divider", x, y, r, ca(hex, 28)));
        }
        for (x, y, r, hex) in [
            (120.0, 420.0, 26.0, 0xFFFFFF_u32), (960.0, 560.0, 34.0, 0xFFF3A8), (90.0, 980.0, 20.0, 0xFFFFFF), (1000.0, 1040.0, 26.0, 0xFFFFFF),
            (230.0, 1400.0, 30.0, 0xFFF3A8), (860.0, 1440.0, 22.0, 0xFFFFFF), (60.0, 1330.0, 16.0, 0xFFFFFF), (1010.0, 1330.0, 18.0, 0xFFFFFF),
            (520.0, 130.0, 22.0, 0xFFFFFF), (300.0, 170.0, 14.0, 0xFFFFFF), (740.0, 110.0, 18.0, 0xFFF3A8), (440.0, 1560.0, 18.0, 0xFFFFFF),
        ] {
            s.elements.push(sparkle("Confetti", x, y, r, c(hex)));
        }
        if stage != Stage::Answer {
            for (i, (x, y)) in [(380.0, 520.0), (930.0, 760.0), (70.0, 560.0), (800.0, 1260.0), (200.0, 1250.0), (640.0, 1400.0), (980.0, 1180.0), (120.0, 760.0)].into_iter().enumerate() {
                s.elements.push(rotated(oval("Petal", x, y, 16.0, 9.0, ca(0xFFB3D1, 95)), 30.0 * i as f32));
            }
        }
    };
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            let glow_pink = Shadow { color: ca(0xFF5FA8, 70), offset: Vec2::new(0.0, 0.0), blur: 56.0 };
            s.elements.push(card("Photo card", rect(146.0, 476.0, 788.0, 788.0), white, 78.0, Some(glow_pink)));
        } else {
            s.elements.push(sparkle("Photo tape", 160.0, 500.0, 54.0, white));
            s.elements.push(sparkle("Photo tape", 930.0, 1246.0, 46.0, c(0xFFF3A8)));
            s.elements.push(sparkle("Photo tape", 900.0, 470.0, 22.0, white));
        }
    };

    let lettering = |size: f32| {
        let mut t = style(&heading, size, white);
        t.outline = line_of(blue, 10.0);
        t.shadow = hard(pink, 0.0, 9.0);
        t
    };
    let mut label = style(&body, 30.0, white);
    label.letter_spacing = 9.0;
    label.shadow = hard(ca(0x2B63D9, 70), 0.0, 3.0);
    let mut dial = timer_style(pink, ca(0xFFFFFF, 45), blue, &heading);
    dial.background = Some(Fill::solid(ca(0xFFFFFF, 88)));
    dial.thickness = 24.0;
    dial.font_scale = 0.46;

    build(Art {
        id: ANIME,
        name: "Anime",
        description: "A bright anime sky: towering clouds, light rays, sparkles, falling petals, a lit city and a glowing frame.",
        bg,
        theme: Theme { background: c(0x3E8DF0), text: white, accent: pink, secondary: blue, heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "EPISODE 01", label, label_box())),
        title: text("Title", "What is this called?", lettering(84.0), title_box()),
        photo: image_slot("Photo", photo_box(), 52.0, None),
        timer: timer("Timer", timer_box(), TimerPreset::ProgressRing, COUNTDOWN_MS, dial),
        word: text("Word", "{{word}}", lettering(118.0), word_box()),
        underline: None,
        pron: panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, c(0xE0457B)), pron_box(), Fill::solid(white), 50.0, 16.0),
        headline: text("Headline", "How many did you get right?", lettering(90.0), headline_box()),
        cta: panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, white), cta_box(), Fill::solid(pink), 65.0, 24.0),
    })
}

// ─── Isometric ──────────────────────────────────────────────────────────────

#[must_use]
pub fn isometric() -> Template {
    let (navy, violet, white) = (c(0x26214F), c(0x7A5AE0), Color::WHITE);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 700);
    let bg = gradient(165.0, 0xF2F4FF, None, 0xDCE2FF);
    let violets = [c(0x9B7BFF), c(0x7A5AE0), c(0x5B3DB8)];
    let teals = [c(0x5ED6C8), c(0x34B3A5), c(0x238A7F)];
    let corals = [c(0xFF9A86), c(0xF26F57), c(0xC94E3A)];
    let golds = [c(0xFFD86B), c(0xF2B83A), c(0xC98F1B)];

    let world = move |s: &mut Scene, _stage: Stage| {
        // The drawing grid: two families of lines at thirty degrees.
        for k in -13..=13 {
            let y = 960.0 + k as f32 * 104.0;
            for rot in [30.0, -30.0] {
                s.elements.push(rotated(slab("Divider", -760.0, y - 1.0, 2600.0, 2.0, ca(0x9FAAE6, 38)), rot));
            }
        }
        // A tiled floor along the bottom with blocks standing on it.
        for r in 0..8 {
            for col in 0..10 {
                let cx = col as f32 * 121.2 + if r % 2 == 1 { 60.6 } else { 0.0 };
                let tone = if (r + col) % 2 == 0 { c(0xFFFFFF) } else { c(0xC9C4F7) };
                s.elements.push(iso_tile("Teal circle", cx, 1700.0 + r as f32 * 35.0, 70.0, tone));
            }
        }
        iso_cube(s, "Teal circle", 132.0, 1700.0, 64.0, violets);
        iso_cube(s, "Teal circle", 132.0, 1636.0, 64.0, teals);
        iso_cube(s, "Teal circle", 960.0, 1730.0, 58.0, corals);
        iso_cube(s, "Teal circle", 220.0, 1790.0, 40.0, golds);
        iso_cube(s, "Cloud", 100.0, 130.0, 34.0, golds);
        iso_cube(s, "Cloud", 960.0, 118.0, 30.0, teals);
        for (x, y) in [(300.0, 160.0), (780.0, 190.0), (60.0, 840.0), (1020.0, 800.0), (70.0, 1440.0), (1010.0, 1380.0), (860.0, 1560.0), (400.0, 1600.0), (580.0, 100.0)] {
            s.elements.push(disc("Confetti", x, y, 7.0, ca(0x7A5AE0, 55)));
        }
    };
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            // The picture as a slab with thickness.
            s.elements.push(slab("Photo card", 196.0, 538.0, 724.0, 724.0, c(0x4A3AA8)));
            s.elements.push(slab("Photo card", 166.0, 496.0, 748.0, 748.0, white));
        } else {
            // Towers of cubes on its corners.
            iso_cube(s, "Photo tape", 150.0, 580.0, 52.0, corals);
            iso_cube(s, "Photo tape", 150.0, 528.0, 52.0, golds);
            iso_cube(s, "Photo tape", 936.0, 560.0, 52.0, teals);
            iso_cube(s, "Photo tape", 150.0, 1250.0, 52.0, violets);
            iso_cube(s, "Photo tape", 936.0, 1250.0, 52.0, golds);
            iso_cube(s, "Photo tape", 936.0, 1198.0, 52.0, corals);
            iso_cube(s, "Photo tape", 936.0, 1146.0, 52.0, violets);
        }
    };

    let mut title = style(&heading, 82.0, navy);
    title.shadow = hard(c(0x9B7BFF), 6.0, 6.0);
    let mut word = style(&heading, 118.0, navy);
    word.shadow = hard(c(0x9B7BFF), 8.0, 8.0);
    let mut head = style(&heading, 88.0, navy);
    head.shadow = hard(c(0x9B7BFF), 8.0, 8.0);
    let mut label = style(&body, 28.0, violet);
    label.letter_spacing = 9.0;
    let mut dial = timer_style(violet, c(0xCFD6FF), navy, &heading);
    dial.background = Some(Fill::solid(white));
    dial.thickness = 24.0;
    dial.font_scale = 0.46;

    build(Art {
        id: ISOMETRIC,
        name: "Isometric",
        description: "Isometric blueprint world: a thirty-degree grid, a tiled floor, stacked cubes and a picture with real thickness.",
        bg,
        theme: Theme { background: c(0xF2F4FF), text: navy, accent: violet, secondary: c(0x34B3A5), heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "ISOMETRIC LAB", label, label_box())),
        title: text("Title", "What is this called?", title, title_box()),
        photo: image_slot("Photo", rect(180.0, 510.0, 720.0, 720.0), 0.0, None),
        timer: timer("Timer", timer_box(), TimerPreset::ProgressRing, COUNTDOWN_MS, dial),
        word: text("Word", "{{word}}", word, word_box()),
        underline: Some(shape("Underline", wordpop_core::ShapeKind::Rectangle, underline_box(), Some(Fill::solid(c(0x34B3A5))), None, 6.0)),
        pron: panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, white), pron_box(), Fill::solid(violet), 20.0, 16.0),
        headline: text("Headline", "How many did you get right?", head, headline_box()),
        cta: panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, white), cta_box(), Fill::solid(c(0xF26F57)), 20.0, 24.0),
    })
}

// ─── Claymation ─────────────────────────────────────────────────────────────

#[must_use]
pub fn claymation() -> Template {
    let (plum, white) = (c(0x4A2370), Color::WHITE);
    let (orange, pink, yellow, purple, green) = (c(0xFF8A3D), c(0xFF7FA8), c(0xFFD23F), c(0x8C6BE0), c(0x7BD36B));
    let heading = FontSpec::new("Fredoka", 700);
    let body = FontSpec::new("Nunito", 800);
    let bg = gradient(180.0, 0x8ED6CF, None, 0x5DB7B0);

    let world = move |s: &mut Scene, stage: Stage| {
        // The table, and fingerprints pressed into the clay.
        clay(s, "Teal circle", 540.0, 1950.0, 780.0, 230.0, orange, c(0xC9611F));
        for (x, y, r) in [(300.0, 1850.0, 42.0), (700.0, 1830.0, 54.0), (900.0, 1880.0, 30.0)] {
            for k in 1..=3 {
                s.elements.push(ring("Teal circle", x, y, r * k as f32 / 3.0, ca(0x7A3A10, 14), 3.0));
            }
        }
        // Two characters on the table.
        clay(s, "Confetti", 110.0, 1800.0, 200.0, 150.0, pink, c(0xD94F80));
        eyes(s, "Confetti", 100.0, 1750.0, 26.0, 8.0);
        clay(s, "Confetti", 970.0, 1830.0, 210.0, 140.0, purple, c(0x5B3DB8));
        eyes(s, "Confetti", 955.0, 1790.0, 24.0, -8.0);
        // Round balls beside the countdown.
        clay(s, "Confetti", 920.0, 1330.0, 64.0, 64.0, yellow, c(0xE0A800));
        clay(s, "Confetti", 140.0, 1350.0, 54.0, 54.0, green, c(0x45A838));
        // A clay worm wriggling along the top edge.
        if stage != Stage::Answer {
            for i in 0..9 {
                let tone = if i % 2 == 0 { pink } else { c(0xFFA9C4) };
                clay(s, "Confetti", 250.0 + i as f32 * 74.0, 96.0 + (i % 2) as f32 * 22.0, 40.0, 40.0, tone, c(0xD94F80));
            }
            eyes(s, "Confetti", 238.0, 80.0, 15.0, -4.0);
        }
    };
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            let soft = Shadow { color: Color::BLACK.with_alpha(0x48), offset: Vec2::new(0.0, 22.0), blur: 36.0 };
            s.elements.push(card("Photo card", rect(136.0, 466.0, 808.0, 808.0), orange, 96.0, Some(soft)));
            s.elements.push(card("Photo card", rect(172.0, 502.0, 736.0, 736.0), c(0xC9611F), 62.0, None));
            s.elements.push(opacity(oval("Photo card", 300.0, 492.0, 150.0, 14.0, white), 0.5));
            s.elements.push(opacity(oval("Photo card", 150.0, 640.0, 12.0, 90.0, white), 0.4));
        } else {
            clay(s, "Photo tape", 150.0, 492.0, 48.0, 48.0, purple, c(0x5B3DB8));
            clay(s, "Photo tape", 932.0, 1250.0, 44.0, 44.0, yellow, c(0xE0A800));
            clay(s, "Photo tape", 148.0, 1250.0, 36.0, 36.0, pink, c(0xD94F80));
            clay(s, "Photo tape", 934.0, 494.0, 38.0, 38.0, green, c(0x45A838));
        }
    };

    let lettering = |size: f32| {
        let mut t = style(&heading, size, white);
        t.outline = line_of(plum, 11.0);
        t.shadow = hard(Color::BLACK.with_alpha(0x40), 0.0, 10.0);
        t
    };
    let mut label = style(&body, 28.0, white);
    label.letter_spacing = 9.0;
    label.shadow = hard(ca(0x4A2370, 60), 0.0, 3.0);
    let mut dial = timer_style(yellow, ca(0x4A2370, 30), white, &heading);
    dial.background = Some(Fill::solid(purple));
    dial.thickness = 26.0;
    dial.font_scale = 0.48;
    let boxed = |el: wordpop_core::Element, hex: u32| with_panel_stroke(el, wordpop_core::Stroke { color: c(hex), width: 6.0 });

    let mut template = build(Art {
        id: CLAYMATION,
        name: "Claymation",
        description: "Stop-motion modelling clay: a teal backdrop, a chunky clay frame with beads, googly-eyed blobs and a clay worm.",
        bg,
        theme: Theme { background: c(0x8ED6CF), text: white, accent: yellow, secondary: pink, heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "STOP-MOTION QUIZ", label, label_box())),
        title: boxed(panel_text("Title", "What is this called?", style(&heading, 78.0, plum), rect(110.0, 300.0, 860.0, 170.0), Fill::solid(yellow), 80.0, 22.0), 0xE0A800),
        photo: image_slot("Photo", rect(190.0, 520.0, 700.0, 700.0), 46.0, None),
        timer: timer("Timer", timer_box(), TimerPreset::ProgressRing, COUNTDOWN_MS, dial),
        word: text("Word", "{{word}}", lettering(118.0), word_box()),
        underline: None,
        pron: boxed(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, white), pron_box(), Fill::solid(pink), 50.0, 16.0), 0xD94F80),
        headline: text("Headline", "How many did you get right?", lettering(90.0), headline_box()),
        cta: boxed(panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, plum), cta_box(), Fill::solid(yellow), 65.0, 24.0), 0xE0A800),
    });
    template.thumbnail = Some(super::thumbnails::claymation());
    template
}
