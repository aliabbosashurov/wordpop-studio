//! Thumbnails: builds the cover image of a video from a template's thumbnail design.
//!
//! Like [`crate::build_project`], this is the single path for the preview, the template gallery and the
//! saved file, so what the user sees is what ends up in the JPEG.

use std::collections::BTreeMap;
use std::path::PathBuf;

use wordpop_animation::EvalMode;
use wordpop_core::{
    AssetRef, AssetScope, AutoFit, Canvas, Color, Element, ElementKind, Fill, Fit, Scene, Shadow, Stroke, Template, TextAlign, TextCase,
    TextProps, TextStyle, ThumbnailLink, ThumbnailTitle, TitleBox, Transform, Vec2, VerticalAlign, THUMBNAIL_AT_MS,
};
use wordpop_graphics::{Frame, FontLibrary, Quality, RenderOptions, Renderer, layout_text};

use crate::build::Row;

/// A thumbnail ready to draw.
pub struct ThumbnailRender {
    pub canvas: Canvas,
    pub scene: Scene,
}

/// What the user changed on the video since the thumbnail design was made, to be applied to the thumbnail.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Follow {
    pub font_family: Option<String>,
    pub title_color: Option<Color>,
    pub accent: Option<Color>,
    pub background: Option<Fill>,
}

impl Follow {
    /// The names of the changes, for the interface.
    #[must_use]
    pub fn labels(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.font_family.is_some() {
            out.push("Font");
        }
        if self.title_color.is_some() {
            out.push("Title colour");
        }
        if self.accent.is_some() {
            out.push("Accent colour");
        }
        if self.background.is_some() {
            out.push("Background");
        }
        out
    }
}

/// Compares the video's current look with the one the thumbnail design was made for.
#[must_use]
pub fn follows(template: &Template) -> Follow {
    let (Some(base), Some(now)) = (template.thumbnail.as_ref().and_then(|d| d.link.as_ref()), ThumbnailLink::of(template)) else { return Follow::default() };
    Follow {
        font_family: (now.font_family != base.font_family).then_some(now.font_family),
        title_color: (now.title_color != base.title_color).then_some(now.title_color),
        accent: (now.accent != base.accent).then_some(now.accent),
        background: (now.background != base.background).then_some(now.background),
    }
}

/// Fills the template's thumbnail design: the `title` (its words at the `highlight` positions stand out) is
/// laid out in the title box, and the `image` of each row in `frames` goes into the photo slots, in order.
/// With fewer photos than slots the photos repeat, so a single-question video still gets a full thumbnail.
/// `None` when the template has no thumbnail design.
#[must_use]
pub fn build_thumbnail(template: &Template, frames: &[Row], title: &str, highlight: &[u32], vertical: bool, follow: bool, fonts: &mut FontLibrary) -> Option<ThumbnailRender> {
    let design = template.thumbnail.as_ref()?;
    let (canvas, blueprint) = design.layout(vertical);
    let mut data: BTreeMap<String, String> = BTreeMap::new();

    let with_photo: Vec<&Row> = frames.iter().filter(|r| r.get("image").is_some_and(|v| !v.is_empty())).collect();
    let mut chosen: Vec<Option<&Row>> = Vec::new();
    for n in 0..design.frames as usize {
        let row = (!with_photo.is_empty()).then(|| with_photo[n % with_photo.len()]);
        if let Some(path) = row.and_then(|r| r.get("image")) {
            data.insert(format!("frame{}", n + 1), path.clone());
        }
        chosen.push(row);
    }

    let mut scene = wordpop_project::instantiate::instantiate_scene(blueprint, None, &data);
    for (n, row) in chosen.iter().enumerate() {
        let name = format!("Frame {}", n + 1);
        for el in scene.elements.iter_mut().filter(|e| e.name == name) {
            let ElementKind::Image(img) = &mut el.content else { continue };
            if let Some(source) = &img.source
                && PathBuf::from(&source.path).is_absolute()
            {
                img.source = Some(AssetRef::new(AssetScope::Absolute, source.path.clone()));
            }
            let Some(row) = row else { continue };
            // A cut-out is shown whole; otherwise the photo's own fit choice applies (default: fill the card).
            let cut = row.get("remove_bg").is_some_and(|v| v == "1");
            img.fit = match row.get("fit").map(|v| v.trim().to_lowercase()).as_deref() {
                Some("fit" | "contain") => Fit::Contain,
                Some("stretch") => Fit::Stretch,
                Some("fill" | "cover") => Fit::Cover,
                _ if cut => Fit::Contain,
                _ => Fit::Cover,
            };
        }
    }

    let video_flag = template.item.iter().flat_map(|s| &s.elements).find(|e| e.name == "Flag").and_then(|e| match &e.content {
        ElementKind::Image(img) => img.source.clone(),
        _ => None,
    });
    if let Some(source) = video_flag {
        for el in scene.elements.iter_mut().filter(|e| e.name == "Flag") {
            if let ElementKind::Image(img) = &mut el.content {
                img.source = Some(source.clone());
            }
        }
    }
    let mut spec = design.title.clone();
    if follow {
        let change = follows(template);
        if let Some(family) = change.font_family {
            spec.font.family = family;
        }
        if let Some(color) = change.title_color {
            spec.color = color;
        }
        if let Some(accent) = change.accent {
            spec.highlight_color = accent;
            for el in &mut scene.elements {
                if let ElementKind::Timer(t) = &mut el.content {
                    t.style.primary = accent;
                }
            }
        }
        if let Some(fill) = change.background {
            scene.background.fill = fill;
        }
    }
    let title_box = if vertical { spec.vertical } else { spec.horizontal };
    scene.elements.extend(title_elements(fonts, &spec, &title_box, title, highlight));
    Some(ThumbnailRender { canvas, scene })
}

fn title_style(spec: &ThumbnailTitle, size: f32, color: Color) -> TextStyle {
    TextStyle {
        font: spec.font.clone(),
        size,
        color,
        align: TextAlign::Left,
        vertical_align: VerticalAlign::Middle,
        letter_spacing: size * spec.letter_spacing,
        line_height: 1.0,
        case: if spec.uppercase { TextCase::Upper } else { TextCase::None },
        outline: (spec.outline > 0.0).then_some(Stroke { color: spec.outline_color, width: size * spec.outline }),
        shadow: spec.shadow.map(|s| Shadow { color: s.color, offset: Vec2::new(size * s.dx, size * s.dy), blur: size * s.blur }),
    }
}

/// Reference size the words are measured at; widths scale linearly with the size.
const MEASURE: f32 = 100.0;
/// Distance between lines as a multiple of the letter size.
const LINE_PITCH: f32 = 1.1;

/// Splits widths into `lines` runs of consecutive words so that the widest run is as narrow as possible.
/// Returns the index of the first word of each line.
fn balanced_lines(words: &[f32], space: f32, lines: usize) -> (Vec<usize>, f32) {
    let n = words.len();
    let run = |a: usize, b: usize| words[a..b].iter().sum::<f32>() + space * (b - a - 1) as f32;
    // best[j][i]: narrowest widest-line for the first i words on j lines; cut[j][i]: where the last line starts.
    let mut best = vec![vec![f32::MAX; n + 1]; lines + 1];
    let mut cut = vec![vec![0usize; n + 1]; lines + 1];
    best[0][0] = 0.0;
    for j in 1..=lines {
        for i in j..=n {
            for t in (j - 1)..i {
                if best[j - 1][t] == f32::MAX {
                    continue;
                }
                let widest = best[j - 1][t].max(run(t, i));
                if widest < best[j][i] {
                    best[j][i] = widest;
                    cut[j][i] = t;
                }
            }
        }
    }
    let mut starts = Vec::with_capacity(lines);
    let mut end = n;
    for j in (1..=lines).rev() {
        end = cut[j][end];
        starts.push(end);
    }
    starts.reverse();
    (starts, best[lines][n])
}

/// The title as one text element per word, so a highlighted word can have its own colour. The words are broken
/// into lines of similar width and the letters made as large as the box allows.
fn title_elements(fonts: &mut FontLibrary, spec: &ThumbnailTitle, area: &TitleBox, title: &str, highlight: &[u32]) -> Vec<Element> {
    let words: Vec<String> = title.split_whitespace().map(|w| if spec.uppercase { w.to_uppercase() } else { w.to_owned() }).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let measure = |fonts: &mut FontLibrary, text: &str| layout_text(fonts, text, &title_style(spec, MEASURE, Color::WHITE), 20_000.0, 400.0, AutoFit { enabled: false, min_size: 1.0 }).width;
    let widths: Vec<f32> = words.iter().map(|w| measure(fonts, w)).collect();
    let space = (measure(fonts, "I I") - measure(fonts, "II")).max(MEASURE * 0.2);

    // The line count that allows the largest letters; fewer lines win a tie.
    let mut chosen: Option<(f32, Vec<usize>)> = None;
    for lines in 1..=(spec.max_lines.max(1) as usize).min(words.len()) {
        let (starts, widest) = balanced_lines(&widths, space, lines);
        let size = (area.width / widest * MEASURE).min(area.height / (lines as f32 * LINE_PITCH)).min(area.max_size);
        if chosen.as_ref().is_none_or(|(best, _)| size > *best + 0.5) {
            chosen = Some((size, starts));
        }
    }
    let Some((size, starts)) = chosen else { return Vec::new() };
    let k = size / MEASURE;
    let pitch = size * LINE_PITCH;
    let top = area.y + (area.height - pitch * starts.len() as f32) / 2.0;
    let mut out = Vec::with_capacity(words.len());
    for (line, &first) in starts.iter().enumerate() {
        let last = starts.get(line + 1).copied().unwrap_or(words.len());
        let total = (widths[first..last].iter().sum::<f32>() + space * (last - first - 1) as f32) * k;
        let mut x = area.x + (area.width - total) / 2.0;
        for i in first..last {
            let color = if highlight.contains(&(i as u32)) { spec.highlight_color } else { spec.color };
            let width = widths[i] * k;
            let style = title_style(spec, size, color);
            // The box is wider than the word (and left-aligned) so the outline can never push it onto a second line.
            let transform = Transform::rect(x, top + pitch * line as f32, width + size * 0.4, pitch);
            let text = TextProps { content: words[i].clone(), style, background: None, auto_fit: AutoFit { enabled: false, min_size: 1.0 } };
            out.push(Element::new("Title", transform, ElementKind::Text(text)));
            x += width + space * k;
        }
    }
    out
}

/// Draws the thumbnail at `scale` (1.0 = full size). `placeholders` hatches empty photo slots (preview only).
pub fn render_thumbnail(renderer: &mut Renderer, thumb: &ThumbnailRender, scale: f32, placeholders: bool) -> wordpop_graphics::Result<Frame> {
    let opts = RenderOptions { scale, mode: EvalMode::Settled, quality: Quality::Final, placeholders };
    renderer.render_scene(&thumb.canvas, &thumb.scene, THUMBNAIL_AT_MS, opts)
}

/// Largest file YouTube accepts for a thumbnail.
const MAX_BYTES: usize = 2_000_000;

/// Full-size JPEG, at the best quality that stays under YouTube's 2 MB thumbnail limit.
pub fn thumbnail_jpeg(frame: &Frame) -> wordpop_graphics::Result<Vec<u8>> {
    let mut best = frame.encode_jpeg(92)?;
    for q in [86, 80, 74, 68, 60] {
        if best.len() <= MAX_BYTES {
            break;
        }
        best = frame.encode_jpeg(q)?;
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(image: &str) -> Row {
        Row::from([("image".to_owned(), image.to_owned())])
    }

    fn comic() -> Template {
        wordpop_project::builtin::templates::all().into_iter().find(|t| t.id == "builtin.comic-pop").expect("Comic Pop")
    }

    fn fonts() -> FontLibrary {
        let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        crate::fonts::load_fonts(&assets, &std::env::temp_dir())
    }

    fn build(t: &Template, rows: &[Row], title: &str, highlight: &[u32], vertical: bool) -> Option<ThumbnailRender> {
        build_thumbnail(t, rows, title, highlight, vertical, true, &mut fonts())
    }

    fn photo(scene: &Scene, n: usize) -> Option<String> {
        scene.elements.iter().find(|e| e.name == format!("Frame {n}")).and_then(|e| match &e.content {
            ElementKind::Image(i) => i.source.as_ref().map(|s| s.path.clone()),
            _ => None,
        })
    }

    fn words(scene: &Scene) -> Vec<(String, Color, f32)> {
        scene
            .elements
            .iter()
            .filter(|e| e.name == "Title")
            .filter_map(|e| match &e.content {
                ElementKind::Text(t) => Some((t.content.clone(), t.style.color, e.transform.y)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn only_templates_with_a_design_make_thumbnails() {
        let all = wordpop_project::builtin::templates::all();
        assert!(all.iter().any(|t| t.thumbnail.is_some()));
        let plain = all.iter().find(|t| t.thumbnail.is_none()).unwrap();
        assert!(build(plain, &[], "x", &[], false).is_none());
    }

    #[test]
    fn follows_the_video_shape() {
        let t = comic();
        let wide = build(&t, &[], "Hello", &[], false).unwrap();
        let tall = build(&t, &[], "Hello", &[], true).unwrap();
        assert_eq!((wide.canvas.width, wide.canvas.height), (1920, 1080));
        assert_eq!((tall.canvas.width, tall.canvas.height), (1080, 1920));
    }

    #[test]
    fn photos_fill_the_slots_and_repeat_when_short() {
        let t = comic();
        let three = build(&t, &[row("/a.png"), row("/b.png"), row("/c.png")], "Hi", &[], false).unwrap();
        assert_eq!([1, 2, 3].map(|n| photo(&three.scene, n)), [Some("/a.png".into()), Some("/b.png".into()), Some("/c.png".into())]);
        let one = build(&t, &[row("/a.png")], "Hi", &[], false).unwrap();
        assert_eq!([1, 2, 3].map(|n| photo(&one.scene, n)), ["/a.png"; 3].map(|p| Some(p.to_owned())));
        let none = build(&t, &[Row::new()], "Hi", &[], false).unwrap();
        assert_eq!(photo(&none.scene, 1), None);
    }

    #[test]
    fn the_title_is_split_into_words_and_the_chosen_ones_stand_out() {
        let t = comic();
        let red = t.thumbnail.as_ref().unwrap().title.highlight_color;
        let thumb = build(&t, &[], "Only 1% can beat this quiz!", &[1], false).unwrap();
        let w = words(&thumb.scene);
        assert_eq!(w.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["ONLY", "1%", "CAN", "BEAT", "THIS", "QUIZ!"]);
        assert_eq!(w.iter().filter(|x| x.1 == red).map(|x| x.0.as_str()).collect::<Vec<_>>(), ["1%"]);
        let mut ys: Vec<f32> = w.iter().map(|x| x.2).collect();
        ys.dedup();
        assert_eq!(ys.len(), 3);
    }

    #[test]
    fn short_and_empty_titles_work() {
        let t = comic();
        assert_eq!(words(&build(&t, &[], "Wow", &[], true).unwrap().scene).len(), 1);
        assert!(words(&build(&t, &[], "   ", &[], true).unwrap().scene).is_empty());
    }

    #[test]
    fn every_thumbnail_renders_cleanly_and_stays_under_the_youtube_limit() {
        let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut renderer = Renderer::new(fonts(), std::sync::Arc::new(wordpop_core::AssetRoots { builtin: Some(assets), ..Default::default() }));
        let with_design: Vec<_> = wordpop_project::builtin::templates::all().into_iter().filter(|t| t.thumbnail.is_some()).collect();
        assert!(with_design.len() >= 3, "Comic Pop, Modern Minimal and Claymation have one");
        for t in &with_design {
            for vertical in [false, true] {
                let thumb = build_thumbnail(t, &[], "Only 1% can beat this quiz!", &[1], vertical, true, renderer.fonts_mut()).unwrap();
                let frame = render_thumbnail(&mut renderer, &thumb, 1.0, false).unwrap();
                assert!(frame.diagnostics.is_clean(), "{}: {:?}", t.name, frame.diagnostics);
                let jpeg = thumbnail_jpeg(&frame).unwrap();
                assert!(jpeg.len() <= MAX_BYTES && jpeg.starts_with(&[0xFF, 0xD8]), "{}", t.name);
            }
        }
    }
}

#[cfg(test)]
mod follow_tests {
    use super::*;

    fn comic() -> Template {
        wordpop_project::builtin::templates::all().into_iter().find(|t| t.id == "builtin.comic-pop").unwrap()
    }

    #[test]
    fn an_untouched_video_changes_nothing() {
        for t in wordpop_project::builtin::templates::all().iter().filter(|t| t.thumbnail.is_some()) {
            assert!(t.thumbnail.as_ref().unwrap().link.is_some(), "{} remembers its video's look", t.name);
            assert_eq!(follows(t), Follow::default(), "{}", t.name);
        }
    }

    #[test]
    fn edits_to_the_video_reach_the_thumbnail() {
        let mut t = comic();
        let blue = Color::hex(0x2255FF);
        for el in t.item.iter_mut().flat_map(|s| &mut s.elements) {
            match &mut el.content {
                ElementKind::Text(x) if el.name == "Title" => {
                    x.style.font.family = "Inter".to_owned();
                    x.style.color = blue;
                }
                ElementKind::Timer(x) => x.style.primary = Color::hex(0x00AA66),
                _ => {}
            }
        }
        t.item[0].background.fill = Fill::solid(Color::hex(0x101010));
        assert_eq!(follows(&t).labels(), ["Font", "Title colour", "Accent colour", "Background"]);
        let mut fonts = {
            let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
            crate::fonts::load_fonts(&assets, &std::env::temp_dir())
        };
        let on = build_thumbnail(&t, &[], "Hi 1%", &[1], false, true, &mut fonts).unwrap();
        assert_eq!(on.scene.background.fill, Fill::solid(Color::hex(0x101010)));
        let words: Vec<_> = on.scene.elements.iter().filter(|e| e.name == "Title").collect();
        let style = |i: usize| match &words[i].content {
            ElementKind::Text(x) => x.style.clone(),
            _ => unreachable!(),
        };
        assert_eq!((style(0).font.family.as_str(), style(0).color), ("Inter", blue));
        assert_eq!(style(1).color, Color::hex(0x00AA66));
        let off = build_thumbnail(&t, &[], "Hi 1%", &[1], false, false, &mut fonts).unwrap();
        assert_eq!(off.scene.background.fill, Fill::solid(Color::hex(0xFFE14D)));
    }
}
