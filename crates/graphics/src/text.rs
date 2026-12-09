//! Text layout: shaping with cosmic-text, conversion of glyphs to vector
//! outlines and automatic fitting.

use cosmic_text::{Attrs, Buffer, CacheKey, CacheKeyFlags, Command, Family, Metrics, Shaping, Style, Weight, Wrap};
use tiny_skia::{Path, PathBuilder, Transform};
use wordpop_core::{AutoFit, TextAlign, TextStyle, VerticalAlign};

use crate::fonts::FontLibrary;

/// The result of laying text out inside a box.
#[derive(Debug, Clone)]
pub struct TextLayout {
    /// All glyph outlines in box-local coordinates. `None` for blank text.
    pub path: Option<Path>,
    /// Font size actually used (after auto-fit).
    pub font_size: f32,
    /// Whether the text still overflows at the smallest permitted size.
    pub overflow: bool,
    /// Whether the requested family was found.
    pub family_found: bool,
}

struct Shaped {
    path: Option<Path>,
    width: f32,
    height: f32,
}

fn align(a: TextAlign) -> cosmic_text::Align {
    match a {
        TextAlign::Left => cosmic_text::Align::Left,
        TextAlign::Center => cosmic_text::Align::Center,
        TextAlign::Right => cosmic_text::Align::Right,
    }
}

fn shape(fonts: &mut FontLibrary, text: &str, style: &TextStyle, size: f32, area_w: f32) -> Shaped {
    let line_height = (size * style.line_height).max(1.0);
    let family_name = style.font.family.as_str();
    let family = if family_name.is_empty() { Family::SansSerif } else { Family::Name(family_name) };
    let attrs = Attrs::new()
        .family(family)
        .weight(Weight(style.font.weight.clamp(1, 1000)))
        .style(if style.font.italic { Style::Italic } else { Style::Normal })
        .letter_spacing(if size > 0.0 { style.letter_spacing / size } else { 0.0 })
        .cache_key_flags(CacheKeyFlags::DISABLE_HINTING);

    let system = &mut fonts.system;
    let mut buffer = Buffer::new(system, Metrics::new(size, line_height));
    buffer.set_wrap(Wrap::Word);
    buffer.set_size(Some(area_w.max(1.0)), None);
    buffer.set_text(text, &attrs, Shaping::Advanced, Some(align(style.align)));
    buffer.shape_until_scroll(system, false);

    let mut pb = PathBuilder::new();
    let (mut width, mut height) = (0.0f32, 0.0f32);
    for run in buffer.layout_runs() {
        width = width.max(run.line_w);
        height = height.max(run.line_top + run.line_height);
        for glyph in run.glyphs {
            let (key, _, _) = CacheKey::new(
                glyph.font_id,
                glyph.glyph_id,
                glyph.font_size,
                (0.0, 0.0),
                glyph.font_weight,
                glyph.cache_key_flags,
            );
            let ox = glyph.x + glyph.font_size * glyph.x_offset;
            let oy = run.line_y + glyph.y - glyph.font_size * glyph.y_offset;
            if let Some(commands) = fonts.swash.get_outline_commands(system, key) {
                append_outline(&mut pb, commands, ox, oy);
            }
        }
    }
    Shaped { path: pb.finish(), width, height }
}

/// Converts swash outline commands (y-up) into canvas space (y-down).
fn append_outline(pb: &mut PathBuilder, commands: &[Command], ox: f32, oy: f32) {
    let p = |x: f32, y: f32| (ox + x, oy - y);
    for cmd in commands {
        match *cmd {
            Command::MoveTo(a) => {
                let (x, y) = p(a.x, a.y);
                pb.move_to(x, y);
            }
            Command::LineTo(a) => {
                let (x, y) = p(a.x, a.y);
                pb.line_to(x, y);
            }
            Command::QuadTo(c, a) => {
                let ((cx, cy), (x, y)) = (p(c.x, c.y), p(a.x, a.y));
                pb.quad_to(cx, cy, x, y);
            }
            Command::CurveTo(c1, c2, a) => {
                let ((x1, y1), (x2, y2), (x, y)) = (p(c1.x, c1.y), p(c2.x, c2.y), p(a.x, a.y));
                pb.cubic_to(x1, y1, x2, y2, x, y);
            }
            Command::Close => pb.close(),
        }
    }
}

fn fits(s: &Shaped, area_w: f32, area_h: f32) -> bool {
    s.width <= area_w + 0.5 && s.height <= area_h + 0.5
}

/// Lays out `text` inside an `area_w × area_h` box (box-local coordinates
/// start at the area's top-left corner), shrinking the font if `auto_fit`
/// requires it.
pub fn layout_text(
    fonts: &mut FontLibrary,
    text: &str,
    style: &TextStyle,
    area_w: f32,
    area_h: f32,
    auto_fit: AutoFit,
) -> TextLayout {
    let family_found = style.font.family.is_empty() || fonts.has_family(&style.font.family);
    let mut size = style.size.max(1.0);
    let mut shaped = shape(fonts, text, style, size, area_w);

    if auto_fit.enabled && !fits(&shaped, area_w, area_h) {
        let (mut lo, mut hi) = (auto_fit.min_size.clamp(1.0, size), size);
        let mut best = None;
        for _ in 0..10 {
            let mid = (lo + hi) / 2.0;
            let candidate = shape(fonts, text, style, mid, area_w);
            if fits(&candidate, area_w, area_h) {
                lo = mid;
                best = Some((mid, candidate));
            } else {
                hi = mid;
            }
            if hi - lo < 0.5 {
                break;
            }
        }
        (size, shaped) = best.unwrap_or_else(|| {
            let min = auto_fit.min_size.clamp(1.0, size);
            (min, shape(fonts, text, style, min, area_w))
        });
    }

    let overflow = !fits(&shaped, area_w, area_h);
    let dy = match style.vertical_align {
        VerticalAlign::Top => 0.0,
        VerticalAlign::Middle => (area_h - shaped.height) / 2.0,
        VerticalAlign::Bottom => area_h - shaped.height,
    };
    let path = shaped.path.and_then(|p| p.transform(Transform::from_translate(0.0, dy)));
    TextLayout { path, font_size: size, overflow, family_found }
}

