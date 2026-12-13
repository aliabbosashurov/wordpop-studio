//! Thumbnail designs: the cover image of a video, per template.
//!
//! A design is two blueprints, one for long videos (1920×1080) and one for Reels / Shorts (1080×1920), drawn from
//! the same elements as video scenes. The user's photos fill the image elements bound to `frame1`…`frameN`; the
//! title is laid out word by word when a thumbnail is built, inside the box the design gives it.

use wordpop_core::{
    Background, Color, Element, ElementKind, Fill, FontSpec, Scene, Shadow, ShapeKind, Stroke, ThumbnailDesign, ThumbnailTitle,
    TimerPreset, TitleBox, TitleShadow, Vec2,
};

use super::kit::*;
use super::styles::{c, clay, disc, eyes, oval, slab};

// ─── Shared ─────────────────────────────────────────────────────────────────

/// Where the pieces go on one canvas. All numbers are canvas pixels.
struct Geo {
    w: f32,
    h: f32,
    /// Corner and size of the flag badge.
    flag: (f32, f32, f32),
    title: TitleBox,
    /// Photo cards, back to front: x, y, width, height, rotation in degrees.
    cards: [(f32, f32, f32, f32, f32); 3],
    /// The "?" badge: centre and radius.
    badge: (f32, f32, f32),
    /// The countdown: centre and diameter.
    ring: (f32, f32, f32),
}

/// An image element filled with the n-th photo of the thumbnail.
fn photo(n: usize, t: wordpop_core::Transform, radius: f32, deg: f32) -> Element {
    let mut el = image_slot(&format!("Frame {n}"), t, radius, None);
    if let ElementKind::Image(img) = &mut el.content {
        img.binding = Some(format!("frame{n}"));
    }
    rotated(el, deg)
}

/// The countdown, drawn where the video's timer would show "3".
fn countdown(name: &str, (cx, cy, d): (f32, f32, f32), preset: TimerPreset, style: wordpop_core::TimerStyle) -> Element {
    timer(name, rect(cx - d / 2.0, cy - d / 2.0, d, d), preset, 3_000, style)
}

const DEFAULT_TITLE: &str = "Only 1% can beat this quiz!";

// ─── Comic Pop ──────────────────────────────────────────────────────────────

const INK: u32 = 0x111111;
const YELLOW: u32 = 0xFFE14D;
const RED: u32 = 0xFF3B3B;
const ORANGE: u32 = 0xFF9F1C;

/// Comic Pop's placement: the shared geometry plus its own pieces.
struct Comic {
    g: Geo,
    /// Centre the rays shoot out from.
    rays: (f32, f32),
    /// The red label stuck on the first card: x, y, width, height, rotation.
    tape: (f32, f32, f32, f32, f32),
    /// Width of the page border, and of everything drawn with ink.
    frame: f32,
    ink: f32,
}

fn comic_layout(vertical: bool) -> Comic {
    if vertical {
        Comic {
            g: Geo {
                w: 1080.0,
                h: 1920.0,
                flag: (70.0, 70.0, 100.0),
                title: TitleBox { x: 70.0, y: 232.0, width: 940.0, height: 560.0, max_size: 160.0 },
                cards: [(60.0, 880.0, 480.0, 510.0, -4.0), (540.0, 836.0, 480.0, 510.0, 3.0), (290.0, 1150.0, 500.0, 530.0, -1.5)],
                badge: (880.0, 1640.0, 190.0),
                ring: (190.0, 1650.0, 300.0),
            },
            rays: (540.0, 980.0),
            tape: (92.0, 1150.0, 210.0, 90.0, -3.0),
            frame: 14.0,
            ink: 9.0,
        }
    } else {
        Comic {
            g: Geo {
                w: 1920.0,
                h: 1080.0,
                flag: (100.0, 50.0, 80.0),
                title: TitleBox { x: 1030.0, y: 170.0, width: 800.0, height: 520.0, max_size: 150.0 },
                cards: [(93.0, 150.0, 457.0, 493.0, -3.0), (493.0, 214.0, 457.0, 486.0, 2.0), (250.0, 479.0, 500.0, 507.0, -1.5)],
                badge: (945.0, 862.0, 168.0),
                ring: (1433.0, 845.0, 330.0),
            },
            rays: (1290.0, 540.0),
            tape: (150.0, 535.0, 182.0, 80.0, -2.0),
            frame: 12.0,
            ink: 8.0,
        }
    }
}

/// The star-shaped speech bubble: `spikes` points alternating between the outer and the inner radius.
fn starburst(name: &str, (cx, cy, r): (f32, f32, f32), spikes: u32, fill: Color, stroke: Stroke) -> Element {
    let pts: Vec<(f32, f32)> = (0..spikes * 2)
        .map(|i| {
            let a = (i as f32 / (spikes * 2) as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let wobble = if i % 4 == 0 { 1.0 } else { 0.9 };
            let rr = if i % 2 == 0 { r * wobble } else { r * 0.68 };
            (cx + rr * a.cos(), cy + rr * a.sin())
        })
        .collect();
    poly(name, &pts, Some(Fill::solid(fill)), Some(stroke))
}

fn page(l: &Comic) -> Scene {
    let orange = Color::hex(ORANGE);
    let mut scene = Scene::new("Thumbnail", 4_000, Background::solid(Color::hex(YELLOW)));

    // Rays from a point behind the title.
    let reach = (l.g.w * l.g.w + l.g.h * l.g.h).sqrt() * 1.1;
    for i in 0..18 {
        let ray = slab("Ray", l.rays.0 - reach / 2.0, l.rays.1 - 8.0, reach, 16.0, orange);
        scene.elements.push(rotated(opacity(ray, 0.4), i as f32 * 10.0));
    }
    // Halftone dots fading away from two opposite corners.
    let step = l.g.w.min(l.g.h) * 0.043;
    let biggest = step * 0.78;
    for (cx, cy, sx, sy) in [(0.0, 0.0, 1.0, 1.0), (l.g.w, l.g.h, -1.0, -1.0)] {
        for gy in 0..10 {
            for gx in 0..12 {
                let d = biggest - (gx + gy) as f32 * biggest / 15.0;
                if d < 6.0 {
                    continue;
                }
                let x = cx + sx * (step * 0.7 + gx as f32 * step + if gy % 2 == 1 { step / 2.0 } else { 0.0 });
                let y = cy + sy * (step * 0.7 + gy as f32 * step);
                scene.elements.push(opacity(circle("Dot", x - d / 2.0, y - d / 2.0, d, orange), 0.9));
            }
        }
    }
    scene
}

fn comic_scene(l: &Comic) -> Scene {
    let ink = Color::hex(INK);
    let white = Color::WHITE;
    let red = Color::hex(RED);
    let mut scene = page(l);

    let f = l.frame;
    for (x, y, w, h) in [(0.0, 0.0, l.g.w, f), (0.0, l.g.h - f, l.g.w, f), (0.0, 0.0, f, l.g.h), (l.g.w - f, 0.0, f, l.g.h)] {
        scene.elements.push(slab("Border", x, y, w, h, ink));
    }

    let (fx, fy, fs) = l.g.flag;
    scene.elements.push(flag(rect(fx, fy, fs, fs), fs * 0.16, Some(Stroke { color: ink, width: l.ink * 0.75 }), "us"));

    let card = |scene: &mut Scene, n: usize, (x, y, w, h, deg): (f32, f32, f32, f32, f32)| {
        let off = l.ink * 1.7;
        scene.elements.push(rotated(slab("Card shadow", x + off, y + off, w, h, ink), deg));
        let body = shape("Card", ShapeKind::Rectangle, rect(x, y, w, h), Some(Fill::solid(white)), Some(Stroke { color: ink, width: l.ink }), 0.0);
        scene.elements.push(rotated(body, deg));
        let pad = l.ink * 1.6;
        scene.elements.push(photo(n, rect(x + pad, y + pad, w - pad * 2.0, h - pad * 2.0), 0.0, deg));
    };
    card(&mut scene, 1, l.g.cards[0]);
    card(&mut scene, 2, l.g.cards[1]);
    let (tx, ty, tw, th, tdeg) = l.tape;
    scene.elements.push(rotated(
        shape("Tape", ShapeKind::Rectangle, rect(tx, ty, tw, th), Some(Fill::solid(red)), Some(Stroke { color: ink, width: l.ink }), 0.0),
        tdeg,
    ));
    card(&mut scene, 3, l.g.cards[2]);

    let rd = l.g.ring.2;
    let mut ring = timer_style(red, ink.with_alpha(0x22), ink, &FontSpec::new("Poppins", 800));
    ring.background = Some(Fill::solid(white));
    ring.thickness = rd * 0.085;
    ring.font_scale = 0.5;
    scene.elements.push(countdown("Timer", l.g.ring, TimerPreset::ProgressRing, ring));

    scene.elements.push(starburst("Burst", l.g.badge, 12, red, Stroke { color: ink, width: l.ink * 0.7 }));
    let (bx, by, br) = l.g.badge;
    let mut q = style(&FontSpec::new("Poppins", 800), br * 1.05, white);
    q.outline = Some(Stroke { color: ink, width: br * 0.07 });
    scene.elements.push(text("Badge", "?", q, rect(bx - br * 0.6, by - br * 0.6, br * 1.2, br * 1.2)));
    scene
}

/// Comic Pop's thumbnail: three photos on pasted cards, the headline in lettering, a burst and a ring.
#[must_use]
pub fn comic_pop() -> ThumbnailDesign {
    let (h, v) = (comic_layout(false), comic_layout(true));
    let title = ThumbnailTitle {
        default: DEFAULT_TITLE.to_owned(),
        font: FontSpec::new("Poppins", 800),
        color: Color::WHITE,
        highlight_color: Color::hex(RED),
        outline_color: Color::hex(INK),
        outline: 0.062,
        shadow: Some(TitleShadow { color: Color::hex(INK), dx: 0.06, dy: 0.06, blur: 0.0 }),
        uppercase: true,
        letter_spacing: 0.025,
        max_lines: 3,
        horizontal: h.g.title,
        vertical: v.g.title,
    };
    ThumbnailDesign { link: None, title, frames: 3, horizontal: comic_scene(&h), vertical: comic_scene(&v) }
}

// ─── Modern Minimal ─────────────────────────────────────────────────────────

fn minimal_geo(vertical: bool) -> Geo {
    if vertical {
        Geo {
            w: 1080.0,
            h: 1920.0,
            flag: (80.0, 80.0, 76.0),
            title: TitleBox { x: 80.0, y: 230.0, width: 920.0, height: 540.0, max_size: 160.0 },
            cards: [(70.0, 840.0, 450.0, 480.0, 0.0), (310.0, 1000.0, 450.0, 480.0, 0.0), (560.0, 1160.0, 450.0, 480.0, 0.0)],
            badge: (160.0, 1640.0, 80.0),
            ring: (900.0, 1735.0, 230.0),
        }
    } else {
        Geo {
            w: 1920.0,
            h: 1080.0,
            flag: (90.0, 56.0, 68.0),
            title: TitleBox { x: 1010.0, y: 170.0, width: 830.0, height: 520.0, max_size: 150.0 },
            cards: [(90.0, 150.0, 400.0, 430.0, 0.0), (330.0, 300.0, 400.0, 430.0, 0.0), (570.0, 450.0, 400.0, 430.0, 0.0)],
            badge: (1085.0, 905.0, 62.0),
            ring: (1640.0, 850.0, 240.0),
        }
    }
}

fn minimal_scene(g: &Geo) -> Scene {
    let ink = Color::hex(0x111111);
    let rule = Color::hex(0xE6E6E6);
    let mut scene = Scene::new("Thumbnail", 4_000, Background::solid(Color::WHITE));
    // A thin black frame keeps the white thumbnail from dissolving into a white page.
    let inset = 10.0;
    let mut border = Element::rectangle("Border", rect(inset, inset, g.w - inset * 2.0, g.h - inset * 2.0), Fill::solid(Color::WHITE), 34.0);
    if let ElementKind::Shape(sh) = &mut border.content {
        sh.fill = None;
        sh.stroke = Some(Stroke { color: ink, width: inset });
    }
    scene.elements.push(border);
    let (fx, fy, fs) = g.flag;
    scene.elements.push(flag(rect(fx, fy, fs, fs), 14.0, Some(Stroke { color: rule, width: 4.0 }), "us"));
    for (n, &(x, y, w, h, deg)) in g.cards.iter().enumerate() {
        let body = card("Card", rect(x, y, w, h), Color::WHITE, 30.0, Some(Shadow { color: ink.with_alpha(0x33), offset: Vec2::new(0.0, 22.0), blur: 44.0 }));
        let mut body = rotated(body, deg);
        if let ElementKind::Shape(sh) = &mut body.content {
            sh.stroke = Some(Stroke { color: rule, width: 3.0 });
        }
        scene.elements.push(body);
        let pad = 18.0;
        scene.elements.push(photo(n + 1, rect(x + pad, y + pad, w - pad * 2.0, h - pad * 2.0), 16.0, deg));
    }
    let mut dial = timer_style(ink, Color::hex(0xE6E6E6), ink, &FontSpec::new("Inter", 800));
    dial.thickness = g.ring.2 * 0.07;
    dial.font_scale = 0.5;
    dial.background = Some(Fill::solid(Color::WHITE));
    scene.elements.push(countdown("Timer", g.ring, TimerPreset::MinimalCircle, dial));
    let (bx, by, br) = g.badge;
    scene.elements.push(disc("Badge disc", bx, by, br, ink));
    scene.elements.push(text("Badge", "?", style(&FontSpec::new("Inter", 800), br * 1.25, Color::WHITE), rect(bx - br, by - br, br * 2.0, br * 2.0)));
    scene
}

/// Modern Minimal's thumbnail: white, black type, three clean cards in a cascade and a thin ring.
#[must_use]
pub fn modern_minimal() -> ThumbnailDesign {
    let (h, v) = (minimal_geo(false), minimal_geo(true));
    ThumbnailDesign {
        link: None,
        title: ThumbnailTitle {
            default: DEFAULT_TITLE.to_owned(),
            font: FontSpec::new("Inter", 800),
            color: Color::hex(0x111111),
            highlight_color: Color::hex(0xFF3B30),
            outline_color: Color::BLACK,
            outline: 0.0,
            shadow: None,
            uppercase: false,
            letter_spacing: -0.01,
            max_lines: 3,
            horizontal: h.title,
            vertical: v.title,
        },
        frames: 3,
        horizontal: minimal_scene(&h),
        vertical: minimal_scene(&v),
    }
}

// ─── Claymation ─────────────────────────────────────────────────────────────

fn clay_geo(vertical: bool) -> Geo {
    if vertical {
        Geo {
            w: 1080.0,
            h: 1920.0,
            flag: (80.0, 150.0, 96.0),
            title: TitleBox { x: 70.0, y: 270.0, width: 940.0, height: 540.0, max_size: 160.0 },
            cards: [(70.0, 880.0, 470.0, 500.0, -4.0), (530.0, 850.0, 470.0, 500.0, 3.0), (300.0, 1180.0, 480.0, 510.0, -1.5)],
            badge: (900.0, 1620.0, 110.0),
            ring: (170.0, 1690.0, 270.0),
        }
    } else {
        Geo {
            w: 1920.0,
            h: 1080.0,
            flag: (90.0, 50.0, 80.0),
            title: TitleBox { x: 1030.0, y: 170.0, width: 800.0, height: 520.0, max_size: 150.0 },
            cards: [(90.0, 170.0, 450.0, 480.0, -3.0), (480.0, 220.0, 450.0, 470.0, 2.0), (250.0, 500.0, 480.0, 490.0, -1.5)],
            badge: (930.0, 880.0, 100.0),
            ring: (1430.0, 850.0, 310.0),
        }
    }
}

fn clay_scene(g: &Geo) -> Scene {
    let (plum, white) = (c(0x4A2370), Color::WHITE);
    let (orange, pink, yellow, purple, green) = (c(0xFF8A3D), c(0xFF7FA8), c(0xFFD23F), c(0x8C6BE0), c(0x7BD36B));
    let mut scene = Scene::new("Thumbnail", 4_000, super::common::gradient(180.0, 0x8ED6CF, None, 0x5DB7B0));
    let unit = g.w.min(g.h) / 1080.0;
    let wide = g.w > g.h;

    clay(&mut scene, "Table", g.w / 2.0, g.h + 120.0 * unit, g.w * 0.72, 330.0 * unit, orange, c(0xC9611F));
    if wide {
        clay(&mut scene, "Blob", 1780.0, 960.0, 120.0, 90.0, pink, c(0xD94F80));
        eyes(&mut scene, "Blob", 1770.0, 930.0, 18.0, 5.0);
        clay(&mut scene, "Blob", 1100.0, 1010.0, 80.0, 62.0, purple, c(0x5B3DB8));
        eyes(&mut scene, "Blob", 1092.0, 990.0, 13.0, -4.0);
        clay(&mut scene, "Ball", 1780.0, 720.0, 44.0, 44.0, yellow, c(0xE0A800));
        clay(&mut scene, "Ball", 960.0, 120.0, 40.0, 40.0, green, c(0x45A838));
    } else {
        clay(&mut scene, "Blob", 930.0, 1790.0, 150.0, 100.0, pink, c(0xD94F80));
        eyes(&mut scene, "Blob", 920.0, 1760.0, 22.0, 6.0);
        clay(&mut scene, "Blob", 480.0, 1850.0, 90.0, 66.0, purple, c(0x5B3DB8));
        eyes(&mut scene, "Blob", 472.0, 1830.0, 15.0, -4.0);
        clay(&mut scene, "Ball", 960.0, 1330.0, 50.0, 50.0, yellow, c(0xE0A800));
    }
    let (steps, x0, y0, dx) = if wide { (10, 1000.0, 70.0, 80.0) } else { (9, 250.0, 76.0, 74.0) };
    for i in 0..steps {
        let tone = if i % 2 == 0 { pink } else { c(0xFFA9C4) };
        clay(&mut scene, "Worm", x0 + i as f32 * dx, y0 + (i % 2) as f32 * 22.0, 40.0, 40.0, tone, c(0xD94F80));
    }
    eyes(&mut scene, "Worm", x0 - 12.0, y0 - 16.0, 15.0, -4.0);

    let (fx, fy, fs) = g.flag;
    scene.elements.push(flag(rect(fx, fy, fs, fs), fs / 2.0, Some(Stroke { color: c(0xFFD23F), width: 7.0 }), "us"));

    for (n, &(x, y, w, h, deg)) in g.cards.iter().enumerate() {
        let soft = Shadow { color: Color::BLACK.with_alpha(0x48), offset: Vec2::new(0.0, 24.0), blur: 38.0 };
        scene.elements.push(rotated(card("Frame rim", rect(x, y, w, h), orange, 90.0, Some(soft)), deg));
        scene.elements.push(rotated(card("Frame well", rect(x + 22.0, y + 22.0, w - 44.0, h - 44.0), c(0xC9611F), 62.0, None), deg));
        scene.elements.push(photo(n + 1, rect(x + 36.0, y + 36.0, w - 72.0, h - 72.0), 44.0, deg));
        scene.elements.push(rotated(opacity(oval("Frame shine", x + w * 0.3, y + 11.0, w * 0.14, 6.0, white), 0.5), deg));
    }

    let mut dial = timer_style(yellow, ca_plum(), white, &FontSpec::new("Fredoka", 700));
    dial.background = Some(Fill::solid(purple));
    dial.thickness = g.ring.2 * 0.09;
    dial.font_scale = 0.5;
    scene.elements.push(countdown("Timer", g.ring, TimerPreset::ProgressRing, dial));

    let (bx, by, br) = g.badge;
    clay(&mut scene, "Badge", bx, by, br, br, yellow, c(0xE0A800));
    let mut q = style(&FontSpec::new("Fredoka", 700), br * 1.3, plum);
    q.shadow = Some(Shadow { color: white.with_alpha(0x80), offset: Vec2::new(0.0, 4.0), blur: 0.0 });
    scene.elements.push(text("Badge", "?", q, rect(bx - br, by - br, br * 2.0, br * 2.0)));
    scene
}

fn ca_plum() -> Color {
    Color::hex(0x4A2370).with_alpha(0x1E)
}

/// Claymation's thumbnail: a teal backdrop, chunky clay frames, googly-eyed blobs and a clay worm.
#[must_use]
pub fn claymation() -> ThumbnailDesign {
    let (h, v) = (clay_geo(false), clay_geo(true));
    ThumbnailDesign {
        link: None,
        title: ThumbnailTitle {
            default: DEFAULT_TITLE.to_owned(),
            font: FontSpec::new("Fredoka", 700),
            color: Color::WHITE,
            highlight_color: c(0xFFD23F),
            outline_color: c(0x4A2370),
            outline: 0.085,
            shadow: Some(TitleShadow { color: Color::BLACK.with_alpha(0x40), dx: 0.0, dy: 0.07, blur: 0.0 }),
            uppercase: true,
            letter_spacing: 0.02,
            max_lines: 3,
            horizontal: h.title,
            vertical: v.title,
        },
        frames: 3,
        horizontal: clay_scene(&h),
        vertical: clay_scene(&v),
    }
}
