//! Text layout: shaping with cosmic-text, conversion of glyphs to vector
//! outlines and automatic fitting.

use cosmic_text::{Attrs, Buffer, CacheKey, CacheKeyFlags, Command, Family, Metrics, Shaping, Style, Weight, Wrap};
use cosmic_text::SwashContent;
use tiny_skia::{IntSize, Path, PathBuilder, Pixmap, Transform};
use wordpop_core::{AutoFit, TextAlign, TextStyle, VerticalAlign};

use crate::fonts::FontLibrary;

/// The result of laying text out inside a box.
#[derive(Debug, Clone)]
pub struct TextLayout {
    /// All glyph outlines in box-local coordinates. `None` for blank text.
    pub path: Option<Path>,
    /// Font size actually used (after auto-fit).
    pub font_size: f32,
    /// Width of the widest line of the shaped text, in box-local pixels.
    pub width: f32,
    /// Whether the text still overflows at the smallest permitted size.
    pub overflow: bool,
    /// Whether the requested family was found.
    pub family_found: bool,
    /// Color glyphs (emoji) that have no outline, as premultiplied bitmaps placed in box-local coordinates.
    pub bitmaps: Vec<GlyphBitmap>,
}

/// A color glyph such as an emoji.
#[derive(Debug, Clone)]
pub struct GlyphBitmap {
    pub x: f32,
    pub y: f32,
    pub pixmap: Pixmap,
}

struct Shaped {
    path: Option<Path>,
    bitmaps: Vec<GlyphBitmap>,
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

/// The font that draws emoji. Naming it explicitly matters: symbols such as ⚡ also exist in
/// monochrome fonts, and a trailing variation selector would otherwise render as a missing glyph.
const EMOJI_FAMILY: &str = "Apple Color Emoji";

/// Characters that are emoji by default (without a variation selector) outside the main emoji blocks.
fn is_emoji_base(c: char) -> bool {
    matches!(c as u32,
        0x1F000..=0x1FAFF | 0x231A..=0x231B | 0x23E9..=0x23F3 | 0x25FD..=0x25FE | 0x2614..=0x2615 | 0x2648..=0x2653
        | 0x267F | 0x2693 | 0x26A1 | 0x26AA..=0x26AB | 0x26BD..=0x26BE | 0x26C4..=0x26C5 | 0x26CE | 0x26D4 | 0x26EA
        | 0x26F2..=0x26F3 | 0x26F5 | 0x26FA | 0x26FD | 0x2705 | 0x270A..=0x270B | 0x2728 | 0x274C | 0x274E
        | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27B0 | 0x27BF | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55)
}

/// Splits text into runs, marking the ones that are emoji sequences (including
/// variation selectors, skin tones, joiners and keycaps).
fn emoji_spans(text: &str) -> Vec<(&str, bool)> {
    let mut spans: Vec<(&str, bool)> = Vec::new();
    let mut start = 0;
    let mut current = false;
    let mut chars = text.char_indices().peekable();
    let mut after_joiner = false;
    while let Some((i, c)) = chars.next() {
        let next_is_vs16 = chars.peek().is_some_and(|&(_, n)| n == '\u{FE0F}');
        let part_of_emoji = is_emoji_base(c) || next_is_vs16 || c == '\u{FE0F}' || c == '\u{20E3}' || (current && c == '\u{200D}') || (current && after_joiner);
        after_joiner = current && c == '\u{200D}';
        if part_of_emoji != current {
            if i > start {
                spans.push((&text[start..i], current));
            }
            start = i;
            current = part_of_emoji;
        }
    }
    if start < text.len() {
        spans.push((&text[start..], current));
    }
    spans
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
    let emoji_attrs = attrs.clone().family(Family::Name(EMOJI_FAMILY)).weight(Weight::NORMAL).style(Style::Normal);
    let spans = emoji_spans(text).into_iter().map(|(part, emoji)| (part, if emoji { emoji_attrs.clone() } else { attrs.clone() }));
    buffer.set_rich_text(spans, &attrs, Shaping::Advanced, Some(align(style.align)));
    buffer.shape_until_scroll(system, false);

    let mut pb = PathBuilder::new();
    let mut bitmaps = Vec::new();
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
            // Emoji live in bitmap fonts: draw their colored image instead of an outline.
            let color = fonts.swash.get_image(system, key).as_ref().filter(|i| i.content == SwashContent::Color).and_then(|img| {
                let size = IntSize::from_wh(img.placement.width, img.placement.height)?;
                let mut data = img.data.clone();
                for px in data.as_chunks_mut::<4>().0 {
                    let a = u16::from(px[3]);
                    for c in &mut px[..3] {
                        *c = ((u16::from(*c) * a + 127) / 255) as u8;
                    }
                }
                let pixmap = Pixmap::from_vec(data, size)?;
                Some(GlyphBitmap { x: ox + img.placement.left as f32, y: oy - img.placement.top as f32, pixmap })
            });
            if let Some(bitmap) = color {
                bitmaps.push(bitmap);
            } else if let Some(commands) = fonts.swash.get_outline_commands(system, key) {
                append_outline(&mut pb, commands, ox, oy);
            }
        }
    }
    Shaped { path: pb.finish(), bitmaps, width, height }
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
    let width = shaped.width;
    let dy = match style.vertical_align {
        VerticalAlign::Top => 0.0,
        VerticalAlign::Middle => (area_h - shaped.height) / 2.0,
        VerticalAlign::Bottom => area_h - shaped.height,
    };
    let path = shaped.path.and_then(|p| p.transform(Transform::from_translate(0.0, dy)));
    let bitmaps = shaped.bitmaps.into_iter().map(|b| GlyphBitmap { y: b.y + dy, ..b }).collect();
    TextLayout { path, font_size: size, width, overflow, family_found, bitmaps }
}


#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use wordpop_core::{Color, FontSpec, TextCase};

    #[test]
    fn splits_emoji_runs() {
        assert_eq!(emoji_spans("Hi \u{26A1}\u{FE0F}!"), vec![("Hi ", false), ("\u{26A1}\u{FE0F}", true), ("!", false)]);
        assert_eq!(emoji_spans("plain"), vec![("plain", false)]);
        assert_eq!(emoji_spans("\u{1F468}\u{200D}\u{1F469}"), vec![("\u{1F468}\u{200D}\u{1F469}", true)]);
        assert_eq!(emoji_spans("1\u{FE0F}\u{20E3}x"), vec![("1\u{FE0F}\u{20E3}", true), ("x", false)]);
        assert!(emoji_spans("").is_empty());
    }

    #[test]
    fn emoji_become_color_bitmaps() {
        let mut fonts = FontLibrary::with_system_fonts();
        let style = TextStyle {
            font: FontSpec::new("Helvetica Neue", 700),
            size: 100.0,
            color: Color::WHITE,
            align: TextAlign::Left,
            vertical_align: VerticalAlign::Top,
            letter_spacing: 0.0,
            line_height: 1.15,
            case: TextCase::None,
            outline: None,
            shadow: None,
        };
        let l = layout_text(&mut fonts, "Hi 🔥", &style, 800.0, 300.0, AutoFit::default());
        assert_eq!(l.bitmaps.len(), 1, "the emoji should be drawn as one image");
        let bolt = layout_text(&mut fonts, "What is this called? \u{26A1}\u{FE0F}", &style, 2000.0, 300.0, AutoFit::default());
        assert_eq!(bolt.bitmaps.len(), 1, "the high-voltage emoji should be drawn as one image");
        let b = &l.bitmaps[0];
        assert!(b.pixmap.width() > 20 && b.pixmap.width() < 250, "emoji should be roughly font size, got {}", b.pixmap.width());
        assert!(b.pixmap.pixels().iter().any(|p| p.alpha() > 0 && (p.red() as i32 - p.blue() as i32).abs() > 50), "emoji should be colored");
    }

    /// The app loads no system fonts except the emoji font, so test with exactly that set.
    #[test]
    fn emoji_render_with_the_apps_font_set() {
        let mut fonts = FontLibrary::empty();
        fonts.load_data(std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/body/Inter[opsz,wght].ttf")).unwrap());
        assert!(fonts.load_emoji_font());
        let style = TextStyle {
            font: FontSpec::new("Inter", 800), size: 100.0, color: Color::WHITE, align: TextAlign::Left, vertical_align: VerticalAlign::Top,
            letter_spacing: 0.0, line_height: 1.15, case: TextCase::None, outline: None, shadow: None,
        };
        for t in ["c\u{26A1}\u{FE0F}alled", "c\u{26A1}alled", "c\u{1F525}alled", "c\u{2764}\u{FE0F}alled", "c\u{1F1FA}\u{1F1F8}alled", "c\u{1F44D}\u{1F3FD}alled"] {
            let l = layout_text(&mut fonts, t, &style, 2000.0, 300.0, AutoFit::default());
            assert_eq!(l.bitmaps.len(), 1, "{t:?} should draw one emoji image");
        }
        assert!(!fonts.families().iter().any(|f| f.contains("Emoji")), "the emoji font stays out of the font picker");
    }
}
