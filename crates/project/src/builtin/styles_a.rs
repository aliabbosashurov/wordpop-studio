//! Art-style designs, part one: Cubism, Dada, Futurism and Pop Art.

use wordpop_core::{Background, Color, Fill, FontSpec, Scene, Template, Theme, TimerPreset};

use super::common::*;
use super::kit::*;
use super::styles::*;

// ─── Cubism ─────────────────────────────────────────────────────────────────

#[must_use]
pub fn cubism() -> Template {
    let (paper, ink, cream) = (c(0xE9DEC4), c(0x1B1713), c(0xF6EEDA));
    let (ochre, rust, olive, slate, umber) = (0xC9892B, 0xA4452C, 0x6B7041, 0x4B5B66, 0x5A3E2B);
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 700);

    // The scene broken into planes seen from several sides at once.
    let world = move |s: &mut Scene, _stage: Stage| {
        let planes: [(&[(f32, f32)], u32, u32); 9] = [
            (&[(0.0, 0.0), (520.0, 0.0), (380.0, 420.0), (0.0, 640.0)], olive, 55),
            (&[(520.0, 0.0), (1080.0, 0.0), (1080.0, 380.0), (700.0, 540.0)], ochre, 60),
            (&[(0.0, 640.0), (380.0, 420.0), (470.0, 990.0), (0.0, 1250.0)], slate, 45),
            (&[(1080.0, 380.0), (1080.0, 1030.0), (860.0, 890.0), (700.0, 540.0)], rust, 55),
            (&[(0.0, 1250.0), (470.0, 990.0), (560.0, 1430.0), (0.0, 1510.0)], ochre, 45),
            (&[(860.0, 890.0), (1080.0, 1030.0), (1080.0, 1570.0), (560.0, 1430.0)], slate, 35),
            (&[(0.0, 1510.0), (560.0, 1430.0), (1080.0, 1570.0), (1080.0, 1920.0), (0.0, 1920.0)], umber, 88),
            (&[(560.0, 1430.0), (1080.0, 1570.0), (760.0, 1640.0)], rust, 70),
            (&[(0.0, 1510.0), (330.0, 1470.0), (230.0, 1750.0), (0.0, 1800.0)], olive, 60),
        ];
        for (pts, hex, a) in planes {
            s.elements.push(outlined("Accent circle", pts, ca(hex, a), ca(0x1B1713, 70), 3.0));
        }
        for (a, b) in [((520.0, 0.0), (380.0, 420.0)), ((380.0, 420.0), (470.0, 990.0)), ((700.0, 540.0), (860.0, 890.0)), ((470.0, 990.0), (560.0, 1430.0)), ((0.0, 1250.0), (470.0, 990.0))] {
            s.elements.push(bar("Divider", a, b, 4.0, ca(0x1B1713, 75)));
        }
        // A guitar's round hole and a bowl seen from above, drawn twice from two sides.
        s.elements.push(ring("Divider", 130.0, 1060.0, 96.0, ca(0x1B1713, 80), 5.0));
        s.elements.push(ring("Divider", 130.0, 1060.0, 46.0, ca(0x1B1713, 80), 4.0));
        s.elements.push(ring("Divider", 960.0, 1250.0, 64.0, ca(0x1B1713, 70), 4.0));
        // A scrap of newspaper.
        let mut scrap = slab("Divider", 70.0, 1690.0, 300.0, 150.0, cream);
        scrap.transform.rotation = -6.0;
        s.elements.push(scrap);
        for i in 0..6 {
            let mut l = slab("Divider", 94.0, 1716.0 + i as f32 * 20.0, if i % 3 == 2 { 150.0 } else { 252.0 }, 6.0, ca(0x1B1713, 65));
            l.transform.rotation = -6.0;
            s.elements.push(l);
        }
    };
    // Shifted planes behind the picture, and glass-like shards over its corners.
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            s.elements.push(outlined("Photo card", &[(196.0, 548.0), (962.0, 524.0), (948.0, 1292.0), (214.0, 1316.0)], ca(rust, 75), ink, 4.0));
            s.elements.push(outlined("Photo card", &[(146.0, 496.0), (930.0, 474.0), (926.0, 1262.0), (156.0, 1288.0)], ca(ochre, 95), ink, 5.0));
        } else {
            s.elements.push(poly_solid("Photo tape", &[(180.0, 510.0), (570.0, 510.0), (180.0, 890.0)], ca(0xF6EEDA, 42)));
            s.elements.push(poly_solid("Photo tape", &[(900.0, 1230.0), (520.0, 1230.0), (900.0, 860.0)], ca(slate, 42)));
            s.elements.push(bar("Photo tape", (570.0, 510.0), (180.0, 890.0), 4.0, ca(0x1B1713, 80)));
            s.elements.push(bar("Photo tape", (520.0, 1230.0), (900.0, 860.0), 4.0, ca(0x1B1713, 80)));
            s.elements.push(poly_solid("Photo tape", &[(900.0, 590.0), (968.0, 548.0), (936.0, 724.0)], ca(rust, 85)));
        }
    };

    let mut title = style(&heading, 62.0, ink);
    title.letter_spacing = 1.0;
    let mut word = style(&heading, 112.0, ink);
    word.outline = line_of(cream, 9.0);
    let mut head = style(&heading, 80.0, ink);
    head.outline = line_of(cream, 9.0);
    let mut label = style(&body, 28.0, ink);
    label.letter_spacing = 9.0;
    let mut ring_t = timer_style(c(rust), ca(0x1B1713, 20), ink, &heading);
    ring_t.background = Some(Fill::solid(cream));
    ring_t.thickness = 24.0;
    ring_t.font_scale = 0.46;
    let stroke = |el, w| with_panel_stroke(el, wordpop_core::Stroke { color: ink, width: w });

    build(Art {
        id: CUBISM,
        name: "Cubism",
        description: "Broken planes in ochre, rust and olive, shifted frames, glass-like shards and a scrap of newsprint.",
        bg: Background::solid(paper),
        theme: Theme { background: paper, text: ink, accent: c(rust), secondary: c(ochre), heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "CUBIST STUDIES", label, label_box())),
        title: rotated(stroke(upper(panel_text("Title", "What is this called?", title, rect(90.0, 295.0, 900.0, 180.0), Fill::solid(cream), 0.0, 22.0)), 6.0), -1.5),
        photo: rotated(image_slot("Photo", photo_box(), 0.0, line_of(ink, 8.0)), -2.0),
        timer: timer("Timer", timer_box(), TimerPreset::ProgressRing, COUNTDOWN_MS, ring_t),
        word: upper(text("Word", "{{word}}", word, word_box())),
        underline: None,
        pron: rotated(stroke(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, ink), pron_box(), Fill::solid(c(ochre)), 0.0, 16.0), 5.0), -1.0),
        headline: upper(text("Headline", "How many did you get right?", head, headline_box())),
        cta: stroke(panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, cream), cta_box(), Fill::solid(c(rust)), 0.0, 24.0), 5.0),
    })
}

// ─── Dada ───────────────────────────────────────────────────────────────────

#[must_use]
pub fn dada() -> Template {
    let (news, ink, white) = (c(0xEFE6D0), c(0x141414), Color::WHITE);
    let (red, yellow) = (c(0xE03A2F), c(0xFFD23F));
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 800);

    let world = move |s: &mut Scene, stage: Stage| {
        // Columns of newsprint down both edges.
        for x0 in [22.0_f32, 770.0] {
            for row in 0..42 {
                let w = 150.0 + ((row * 37) % 5) as f32 * 18.0;
                s.elements.push(slab("Divider", x0, 112.0 + row as f32 * 40.0, w, 6.0, ca(0x141414, 20)));
            }
        }
        halftone(s, "Confetti", (34.0, 34.0), (1.0, 1.0), 40.0, 6, 30.0, ca(0x141414, 45));
        // A clock face with hands that keep moving, because nothing here means anything.
        let (cx, cy) = (880.0, 440.0);
        s.elements.push(disc("Divider", cx, cy, 250.0, ca(0xE03A2F, 92)));
        s.elements.push(ring("Divider", cx, cy, 250.0, ink, 8.0));
        for i in 0..12 {
            let a = (i as f32 * 30.0 - 90.0).to_radians();
            s.elements.push(bar("Divider", (cx + 205.0 * a.cos(), cy + 205.0 * a.sin()), (cx + 238.0 * a.cos(), cy + 238.0 * a.sin()), 8.0, ink));
        }
        s.elements.push(slab("Teal circle", cx - 190.0, cy - 7.0, 380.0, 14.0, ink));
        s.elements.push(slab("Teal circle", cx - 120.0, cy - 10.0, 240.0, 20.0, white));
        s.elements.push(disc("Divider", cx, cy, 18.0, ink));
        // An arrow pointing the wrong way, an eye with nobody behind it.
        s.elements.push(poly_solid("Divider", &[(14.0, 760.0), (110.0, 760.0), (110.0, 724.0), (176.0, 790.0), (110.0, 856.0), (110.0, 820.0), (14.0, 820.0)], ink));
        s.elements.push(shape("Divider", wordpop_core::ShapeKind::Ellipse, rect(842.0, 1306.0, 200.0, 108.0), Some(Fill::solid(white)), line_of(ink, 6.0), 0.0));
        s.elements.push(disc("Divider", 942.0, 1360.0, 40.0, red));
        s.elements.push(disc("Divider", 942.0, 1360.0, 17.0, ink));
        // Torn strips and ransom-note letters along the bottom.
        let mut strip = torn("Divider", -60.0, 1686.0, 1200.0, 170.0, 34, 14.0, red);
        strip.transform.rotation = -3.0;
        s.elements.push(strip);
        let mut black = torn("Divider", -60.0, 1790.0, 1200.0, 110.0, 28, 12.0, ink);
        black.transform.rotation = 2.0;
        s.elements.push(black);
        let fonts = [FontSpec::new("Poppins", 800), FontSpec::new("Fredoka", 700), FontSpec::new("Inter", 800), FontSpec::new("Nunito", 800)];
        let tiles: [(&str, f32, f32, f32, u32, u32); 9] = [
            ("D", 54.0, 1690.0, -7.0, 0xFFFFFF, 0x141414),
            ("A", 168.0, 1716.0, 6.0, 0x141414, 0xFFD23F),
            ("D", 282.0, 1688.0, -4.0, 0xFFD23F, 0x141414),
            ("A", 396.0, 1720.0, 8.0, 0xFFFFFF, 0xE03A2F),
            ("!", 504.0, 1692.0, -6.0, 0x2E6BE6, 0xFFFFFF),
            ("N", 664.0, 1712.0, 5.0, 0xFFFFFF, 0x141414),
            ("O", 770.0, 1688.0, -8.0, 0x141414, 0xFFFFFF),
            ("?", 876.0, 1716.0, 7.0, 0xFFD23F, 0x141414),
            ("!", 972.0, 1690.0, -5.0, 0xE03A2F, 0xFFFFFF),
        ];
        if stage != Stage::Answer {
            for (i, (ch, x, y, rot, bg, fg)) in tiles.into_iter().enumerate() {
                let t = panel_text("Confetti", ch, style(&fonts[i % 4], 84.0, c(fg)), rect(x, y, 98.0, 112.0), Fill::solid(c(bg)), 0.0, 4.0);
                s.elements.push(rotated(with_panel_stroke(t, wordpop_core::Stroke { color: ink, width: 3.0 }), rot));
            }
        }
    };
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            let mut shadow = torn("Photo card", 146.0, 482.0, 790.0, 770.0, 18, 18.0, ink);
            shadow.transform.rotation = 2.0;
            s.elements.push(shadow);
            s.elements.push(rotated(slab("Photo card", 214.0, 548.0, 760.0, 740.0, red), -3.0));
            s.elements.push(rotated(slab("Photo card", 164.0, 498.0, 752.0, 744.0, white), 2.0));
        } else {
            s.elements.push(rotated(slab("Photo tape", 118.0, 506.0, 158.0, 44.0, ca(0xFFD23F, 80)), 36.0));
            s.elements.push(rotated(slab("Photo tape", 796.0, 1196.0, 158.0, 44.0, ca(0xFFD23F, 80)), -32.0));
        }
    };

    let mut title = style(&heading, 62.0, ink);
    title.letter_spacing = 1.0;
    let mut label = style(&body, 28.0, ink);
    label.letter_spacing = 10.0;
    let mut clock = timer_style(red, white, ink, &heading);
    clock.font_scale = 0.4;
    let boxed = |el: wordpop_core::Element, w: f32| with_panel_stroke(el, wordpop_core::Stroke { color: ink, width: w });

    build(Art {
        id: DADA,
        name: "Dada",
        description: "Photomontage nonsense: torn paper, ransom-note letters, a restless clock and a taped, crooked photo.",
        bg: Background::solid(news),
        theme: Theme { background: news, text: ink, accent: red, secondary: yellow, heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "NONSENSE QUIZ", label, label_box())),
        title: rotated(boxed(upper(panel_text("Title", "What is this called?", title, rect(90.0, 300.0, 900.0, 176.0), Fill::solid(white), 0.0, 22.0)), 6.0), -2.0),
        photo: rotated(image_slot("Photo", rect(200.0, 528.0, 680.0, 680.0), 0.0, None), 2.0),
        timer: timer("Timer", timer_box(), TimerPreset::Radial, COUNTDOWN_MS, clock),
        word: rotated(boxed(upper(panel_text("Word", "{{word}}", style(&heading, 96.0, ink), rect(110.0, 860.0, 860.0, 170.0), Fill::solid(yellow), 0.0, 10.0)), 7.0), -2.0),
        underline: None,
        pron: rotated(panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, white), pron_box(), Fill::solid(ink), 0.0, 16.0), 1.5),
        headline: rotated(boxed(upper(panel_text("Headline", "How many did you get right?", style(&heading, 70.0, ink), rect(90.0, 540.0, 900.0, 300.0), Fill::solid(white), 0.0, 30.0)), 7.0), -1.5),
        cta: rotated(boxed(panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, white), cta_box(), Fill::solid(red), 0.0, 24.0), 5.0), 1.0),
    })
}

// ─── Futurism ───────────────────────────────────────────────────────────────

#[must_use]
pub fn futurism() -> Template {
    let (red, orange, cream, mustard, black) = (c(0xE63B2E), c(0xFF7A1A), c(0xF2E8D5), c(0xF2A900), c(0x0E0B0A));
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 800);
    let bg = gradient(160.0, 0x16110F, None, 0x2E1713);

    let world = move |s: &mut Scene, _stage: Stage| {
        // Rings of sound and motion, spreading from the top corner.
        s.elements.push(ring("Accent circle", 1040.0, 260.0, 250.0, ca(0xE63B2E, 55), 12.0));
        s.elements.push(ring("Accent circle", 1040.0, 260.0, 380.0, ca(0xFF7A1A, 40), 7.0));
        s.elements.push(ring("Accent circle", 1040.0, 260.0, 520.0, ca(0xF2E8D5, 22), 4.0));
        // Slashes across the foot of the picture.
        s.elements.push(poly_solid("Teal circle", &[(0.0, 1730.0), (1080.0, 1480.0), (1080.0, 1600.0), (0.0, 1850.0)], ca(0xE63B2E, 90)));
        s.elements.push(poly_solid("Teal circle", &[(0.0, 1850.0), (1080.0, 1600.0), (1080.0, 1650.0), (0.0, 1900.0)], ca(0xFF7A1A, 85)));
        s.elements.push(poly_solid("Teal circle", &[(0.0, 1900.0), (1080.0, 1650.0), (1080.0, 1666.0), (0.0, 1916.0)], ca(0xF2E8D5, 75)));
        // Gears: a machine somewhere, running.
        for (cx, cy, r) in [(930.0, 1700.0, 120.0), (790.0, 1800.0, 76.0)] {
            s.elements.push(burst("Confetti", cx, cy, r, r * 0.84, 12, ca(0x6E7B86, 80), None));
            s.elements.push(disc("Divider", cx, cy, r * 0.5, ca(0x0E0B0A, 90)));
            s.elements.push(disc("Divider", cx, cy, r * 0.18, ca(0xF2A900, 90)));
        }
        // Lines of speed, tip first, rushing in from the right.
        for i in 0..16u32 {
            let len = 420.0 + ((i * 97) % 360) as f32;
            let w = 4.0 + ((i * 5) % 10) as f32;
            let tip = 1130.0 - len - ((i * 61) % 250) as f32;
            let y = 130.0 + i as f32 * 108.0 + ((i * 29) % 40) as f32;
            let color = [ca(0xE63B2E, 55), ca(0xFF7A1A, 50), ca(0xF2E8D5, 38)][i as usize % 3];
            s.elements.push(poly_solid("Cloud", &[(tip, y), (tip + len, y - w), (tip + len, y + w)], color));
        }
    };
    // The picture leaves echoes of itself behind: it is already somewhere else.
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            for (k, a) in [(3.0_f32, 16), (2.0, 26), (1.0, 38)] {
                let dx = -52.0 * k;
                s.elements.push(poly_solid("Photo card", &[(180.0 + dx + 44.0, 510.0), (900.0 + dx + 44.0, 510.0), (900.0 + dx, 1230.0), (180.0 + dx, 1230.0)], ca(0xE63B2E, a)));
            }
            s.elements.push(slab("Photo card", 168.0, 498.0, 744.0, 744.0, black));
        } else {
            s.elements.push(poly_solid("Photo tape", &[(900.0, 1230.0), (966.0, 1230.0), (900.0, 1160.0)], red));
            s.elements.push(poly_solid("Photo tape", &[(180.0, 510.0), (114.0, 510.0), (180.0, 580.0)], mustard));
        }
    };

    let mut title = style(&heading, 82.0, cream);
    title.shadow = hard(red, -8.0, 7.0);
    let mut word = style(&heading, 116.0, cream);
    word.shadow = hard(red, -10.0, 8.0);
    let mut head = style(&heading, 84.0, cream);
    head.shadow = hard(red, -9.0, 8.0);
    let mut label = style(&body, 28.0, mustard);
    label.letter_spacing = 9.0;
    let mut gauge = timer_style(orange, ca(0xF2E8D5, 22), cream, &heading);
    gauge.background = Some(Fill::solid(ca(0x0E0B0A, 85)));
    gauge.thickness = 28.0;
    gauge.segments = 16;
    gauge.font_scale = 0.44;

    build(Art {
        id: FUTURISM,
        name: "Futurism",
        description: "Speed and machinery: red rings, slashing diagonals, gears and a photo that leaves echoes of itself.",
        bg,
        theme: Theme { background: c(0x16110F), text: cream, accent: red, secondary: orange, heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "DYNAMISM OF A WORD", label, label_box())),
        title: rotated(upper(text("Title", "What is this called?", title, title_box())), -3.0),
        photo: image_slot("Photo", photo_box(), 0.0, line_of(cream, 10.0)),
        timer: timer("Timer", timer_box(), TimerPreset::Segmented, COUNTDOWN_MS, gauge),
        word: upper(text("Word", "{{word}}", word, word_box())),
        underline: None,
        pron: panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, black), pron_box(), Fill::solid(mustard), 0.0, 16.0),
        headline: upper(text("Headline", "How many did you get right?", head, headline_box())),
        cta: panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, cream), cta_box(), Fill::solid(red), 0.0, 24.0),
    })
}

// ─── Pop Art ────────────────────────────────────────────────────────────────

#[must_use]
pub fn pop_art() -> Template {
    let (ink, white, yellow, red) = (c(0x111111), Color::WHITE, c(0xFFD60A), c(0xE5172E));
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 800);

    // Four flat colours, as in a silkscreen print, each with its own printing dots.
    let world = move |s: &mut Scene, _stage: Stage| {
        for (x, y, hex) in [(0.0, 0.0, 0xFF4F9A_u32), (540.0, 0.0, 0xFFD60A), (0.0, 960.0, 0x20C5E8), (540.0, 960.0, 0xFF7A1F)] {
            s.elements.push(slab("Teal circle", x, y, 540.0, 960.0, c(hex)));
        }
        halftone(s, "Confetti", (0.0, 0.0), (1.0, 1.0), 46.0, 10, 38.0, ca(0xC81466, 60));
        halftone(s, "Confetti", (1080.0, 0.0), (-1.0, 1.0), 46.0, 10, 38.0, ca(0xD99A00, 65));
        halftone(s, "Confetti", (0.0, 1920.0), (1.0, -1.0), 46.0, 10, 38.0, ca(0x0A88A8, 60));
        halftone(s, "Confetti", (1080.0, 1920.0), (-1.0, -1.0), 46.0, 10, 38.0, ca(0xCC4A08, 60));
        s.elements.push(slab("Divider", 532.0, 0.0, 16.0, 1920.0, ink));
        s.elements.push(slab("Divider", 0.0, 952.0, 1080.0, 16.0, ink));
    };
    let pow_font = heading.clone();
    let frame = move |s: &mut Scene, over: bool| {
        if !over {
            s.elements.push(slab("Photo card", 206.0, 536.0, 748.0, 748.0, ink));
            s.elements.push(slab("Photo card", 164.0, 494.0, 748.0, 748.0, white));
        } else {
            // The speech bubble's tail points down at the picture; a "POP!" bursts out of its corner.
            s.elements.push(poly_solid("Photo tape", &[(452.0, 458.0), (588.0, 458.0), (532.0, 584.0)], ink));
            s.elements.push(poly_solid("Photo tape", &[(472.0, 450.0), (570.0, 450.0), (534.0, 548.0)], white));
            s.elements.push(burst("Photo tape", 868.0, 1196.0, 150.0, 92.0, 12, yellow, line_of(ink, 8.0)));
            let mut pow = style(&pow_font, 60.0, red);
            pow.outline = line_of(white, 5.0);
            s.elements.push(rotated(text("Photo tape", "POP!", pow, rect(768.0, 1156.0, 200.0, 80.0)), -12.0));
        }
    };

    let mut label = style(&body, 28.0, ink);
    label.letter_spacing = 8.0;
    let mut dial = timer_style(ink, ca(0x111111, 14), ink, &heading);
    dial.background = Some(Fill::solid(white));
    dial.thickness = 40.0;
    dial.segments = 10;
    dial.font_scale = 0.46;
    let boxed = |el: wordpop_core::Element, w: f32| with_panel_stroke(el, wordpop_core::Stroke { color: ink, width: w });

    build(Art {
        id: POP_ART,
        name: "Pop Art",
        description: "Four-colour silkscreen blocks with printing dots, a speech bubble title and a bursting POP!",
        bg: Background::solid(yellow),
        theme: Theme { background: yellow, text: ink, accent: red, secondary: c(0x20C5E8), heading_font: heading.clone(), body_font: body.clone() },
        world: Box::new(world),
        frame: Box::new(frame),
        label: Some(text("Label", "15 SECONDS OF FAME", label, label_box())),
        title: boxed(panel_text("Title", "What is this called?", style(&heading, 64.0, ink), rect(110.0, 290.0, 860.0, 170.0), Fill::solid(white), 70.0, 22.0), 8.0),
        photo: image_slot("Photo", rect(180.0, 510.0, 716.0, 716.0), 0.0, line_of(ink, 12.0)),
        timer: timer("Timer", timer_box(), TimerPreset::Segmented, COUNTDOWN_MS, dial),
        word: boxed(upper(panel_text("Word", "{{word}}", style(&heading, 96.0, ink), rect(110.0, 860.0, 860.0, 170.0), Fill::solid(white), 0.0, 10.0)), 8.0),
        underline: None,
        pron: panel_text("Pronunciation", "{{pronunciation}}", style(&body, 54.0, yellow), pron_box(), Fill::solid(ink), 0.0, 16.0),
        headline: boxed(upper(panel_text("Headline", "How many did you get right?", style(&heading, 72.0, ink), rect(90.0, 560.0, 900.0, 280.0), Fill::solid(white), 70.0, 30.0)), 8.0),
        cta: panel_text("Call to action", "Follow for a new word every day", style(&heading, 38.0, yellow), cta_box(), Fill::solid(ink), 0.0, 24.0),
    })
}
