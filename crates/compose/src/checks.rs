//! Checks run before anything is exported: problems the user can still fix, in plain words.
//!
//! An [`Issue`] is either an error (the export cannot give a good result, so the interface stops it) or a
//! warning (it will work, but the result may disappoint). Nothing here renders a frame; text fitting uses the
//! same shaper as the renderer, so what is predicted is what will be drawn.

use std::path::{Path, PathBuf};

use wordpop_core::{Color, Element, ElementKind, Fill, Scene, ShapeKind, Template};
use wordpop_graphics::{FontLibrary, layout_text};

use crate::build::Row;
use crate::thumbnail::ThumbnailRender;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub level: Level,
    pub message: String,
}

impl Issue {
    fn error(message: impl Into<String>) -> Self {
        Self { level: Level::Error, message: message.into() }
    }

    fn warning(message: impl Into<String>) -> Self {
        Self { level: Level::Warning, message: message.into() }
    }
}

// ─── Video ──────────────────────────────────────────────────────────────────

/// Text that shrinks below this share of its designed size is called out.
const MIN_SHRINK: f32 = 0.65;
/// Below this contrast ratio text is hard to read (WCAG asks 3:1 even for large text).
const MIN_CONTRAST: f32 = 3.0;

fn word_of(row: &Row) -> &str {
    row.get("word").map_or("", |w| w.trim())
}

fn photo_path(value: &str, images_dir: Option<&Path>) -> PathBuf {
    let p = PathBuf::from(value);
    if p.is_absolute() { p } else { images_dir.map_or(p.clone(), |d| d.join(&p)) }
}

/// Everything wrong or doubtful about making a video of `template` from `rows`.
#[must_use]
pub fn check_video(template: &Template, rows: &[Row], images_dir: Option<&Path>, fonts: &mut FontLibrary) -> Vec<Issue> {
    let mut issues = Vec::new();
    if rows.is_empty() {
        issues.push(Issue::error("There is no question yet."));
    }

    let mut seen: Vec<String> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let (n, word) = (i + 1, word_of(row));
        if word.is_empty() {
            issues.push(Issue::error(format!("Question {n} has no word.")));
        } else if seen.contains(&word.to_lowercase()) {
            issues.push(Issue::warning(format!("“{word}” appears more than once.")));
        }
        seen.push(word.to_lowercase());
        let label = if word.is_empty() { format!("Question {n}") } else { format!("Question {n} “{word}”") };
        match row.get("image").map(|v| v.trim()).filter(|v| !v.is_empty()) {
            None => issues.push(Issue::warning(format!("{label} has no photo."))),
            Some(image) => {
                let path = photo_path(image, images_dir);
                if !path.is_file() {
                    let name = path.file_name().map_or_else(|| image.to_owned(), |n| n.to_string_lossy().into_owned());
                    issues.push(Issue::error(format!("{label}: the photo “{name}” was not found.")));
                }
            }
        }
    }

    let texts = || template.item.iter().flat_map(|s| s.elements.iter().map(move |e| (s, e)));
    // The question title and the answer word must stay readable when they have to be made smaller to fit.
    if let Some((_, el)) = texts().find(|(_, e)| e.name == "Title" && e.visible)
        && let ElementKind::Text(t) = &el.content
    {
        let fitted = layout_text(fonts, &t.style.case.apply(&t.content), &t.style, el.transform.width, el.transform.height, t.auto_fit);
        if fitted.overflow || fitted.font_size < t.style.size * MIN_SHRINK {
            issues.push(Issue::warning(format!(
                "The title is long: its letters shrink from {:.0} to {:.0} px, which is hard to read on a phone. Shorten it.",
                t.style.size, fitted.font_size
            )));
        }
    }
    if let Some((_, el)) = texts().find(|(_, e)| e.name == "Word" && e.visible)
        && let ElementKind::Text(t) = &el.content
    {
        let long: Vec<String> = rows
            .iter()
            .map(word_of)
            .filter(|w| !w.is_empty())
            .filter(|w| {
                let fitted = layout_text(fonts, &t.style.case.apply(w), &t.style, el.transform.width, el.transform.height, t.auto_fit);
                fitted.overflow || fitted.font_size < t.style.size * MIN_SHRINK
            })
            .map(|w| format!("“{w}”"))
            .collect();
        if !long.is_empty() {
            issues.push(Issue::warning(format!("{} {} too long to show at a good size.", long.iter().take(3).cloned().collect::<Vec<_>>().join(", "), if long.len() == 1 { "is" } else { "are" })));
        }
    }

    issues.extend(contrast_issues(template));
    issues
}

// ─── Contrast ───────────────────────────────────────────────────────────────

fn channel(v: u8) -> f32 {
    let s = f32::from(v) / 255.0;
    if s <= 0.039_28 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}

/// Relative luminance (WCAG).
fn luminance(c: Color) -> f32 {
    0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
}

fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn lerp(a: Color, b: Color, t: f32) -> Color {
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color::rgb(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
}

/// The colour of `fill` at a point of the canvas given as fractions (0–1) of its width and height.
fn sample(fill: &Fill, canvas: (f32, f32), nx: f32, ny: f32) -> Color {
    let (stops, t) = match fill {
        Fill::Solid { color } => return *color,
        Fill::LinearGradient { angle, stops } => {
            // Angle 0 runs left to right, 90 top to bottom; the gradient line spans the canvas's projection onto it.
            let (dx, dy) = (angle.to_radians().cos(), angle.to_radians().sin());
            let (px, py) = ((nx - 0.5) * canvas.0, (ny - 0.5) * canvas.1);
            let half = (dx.abs() * canvas.0 + dy.abs() * canvas.1) / 2.0;
            (stops, ((px * dx + py * dy) / half.max(1.0) + 1.0) / 2.0)
        }
        Fill::RadialGradient { stops } => {
            let r = ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt() / 0.5_f32.hypot(0.5);
            (stops, r)
        }
    };
    let t = t.clamp(0.0, 1.0);
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else { return Color::WHITE };
    if t <= first.offset {
        return first.color;
    }
    for pair in stops.windows(2) {
        if t <= pair[1].offset {
            let span = (pair[1].offset - pair[0].offset).max(f32::EPSILON);
            return lerp(pair[0].color, pair[1].color, (t - pair[0].offset) / span);
        }
    }
    last.color
}

/// Share of `a`'s box that lies inside `b`'s.
fn covered(a: &Element, b: &Element) -> f32 {
    let (x0, y0) = (a.transform.x.max(b.transform.x), a.transform.y.max(b.transform.y));
    let (x1, y1) = ((a.transform.x + a.transform.width).min(b.transform.x + b.transform.width), (a.transform.y + a.transform.height).min(b.transform.y + b.transform.height));
    let area = (a.transform.width * a.transform.height).max(1.0);
    ((x1 - x0).max(0.0) * (y1 - y0).max(0.0)) / area
}

/// Text drawn straight on the background with nothing to help it (no outline, no panel, nothing beneath it) whose
/// colour is too close to the background's. Anything uncertain is left alone: a false alarm is worse than a miss.
fn contrast_issues(template: &Template) -> Vec<Issue> {
    let mut out: Vec<Issue> = Vec::new();
    for scene in template.item.iter().chain(&template.outro) {
        if scene.background.image.is_some() {
            continue;
        }
        let canvas = (template.canvas.width as f32, template.canvas.height as f32);
        for (i, el) in scene.elements.iter().enumerate().filter(|(_, e)| e.visible && e.opacity > 0.5) {
            let ElementKind::Text(t) = &el.content else { continue };
            // Only the words the viewer has to read; small decorative labels are meant to be quiet.
            if !["Title", "Word", "Pronunciation", "Headline", "Call to action", "Subline"].contains(&el.name.as_str()) {
                continue;
            }
            if t.background.is_some() || t.style.outline.is_some() || t.style.color.a < 0xC0 || t.style.size < 28.0 || t.content.trim().is_empty() {
                continue;
            }
            let hidden_beneath = scene.elements[..i].iter().filter(|u| u.visible).any(|u| match &u.content {
                ElementKind::Image(_) => covered(el, u) > 0.2,
                ElementKind::Shape(s) => s.shape != ShapeKind::Line && (s.fill.is_some() || s.stroke.is_some()) && covered(el, u) > 0.2,
                _ => false,
            });
            if hidden_beneath {
                continue;
            }
            // Look at the background behind the top, the middle and the bottom of the text.
            let (cx, top, bottom) = ((el.transform.x + el.transform.width / 2.0) / canvas.0, el.transform.y / canvas.1, (el.transform.y + el.transform.height) / canvas.1);
            let worst = [top, (top + bottom) / 2.0, bottom].into_iter().map(|y| contrast(t.style.color, sample(&scene.background.fill, canvas, cx, y))).fold(f32::MAX, f32::min);
            let message = format!("The “{}” text is hard to read on the background (contrast {worst:.1}:1). Change its colour or the background.", el.name);
            if worst < MIN_CONTRAST && !out.iter().any(|i| i.message == message) && !out.iter().any(|i| i.message.contains(&format!("“{}” text", el.name))) {
                out.push(Issue::warning(message));
            }
        }
    }
    out
}

// ─── Thumbnail ──────────────────────────────────────────────────────────────

/// An area of the thumbnail the viewer's app covers or crops, as fractions of its width and height.
#[derive(Debug, Clone, PartialEq)]
pub struct Guide {
    /// `true`: the area is cut away; `false`: something is drawn over it.
    pub cropped: bool,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Where apps cover or crop a thumbnail: YouTube's duration badge on long videos, Instagram's 3:4 profile grid on Reels.
#[must_use]
pub fn guides(vertical: bool) -> Vec<Guide> {
    if vertical {
        let crop = |y, label| Guide { cropped: true, label, x: 0.0, y, width: 1.0, height: 0.125 };
        vec![crop(0.0, "Cut in Instagram's profile grid"), crop(0.875, "Cut in Instagram's profile grid")]
    } else {
        vec![Guide { cropped: false, label: "YouTube duration", x: 0.86, y: 0.87, width: 0.14, height: 0.13 }]
    }
}

/// What is wrong or doubtful about a thumbnail: text under the viewer's app, a title too long to read, no photos.
#[must_use]
pub fn check_thumbnail(thumb: &ThumbnailRender, has_photos: bool, vertical: bool, max_size: f32) -> Vec<Issue> {
    let mut issues = Vec::new();
    let (w, h) = (thumb.canvas.width as f32, thumb.canvas.height as f32);
    let words: Vec<(&Element, f32)> = thumb
        .scene
        .elements
        .iter()
        .filter(|e| e.name == "Title")
        .filter_map(|e| match &e.content {
            ElementKind::Text(t) => Some((e, t.style.size)),
            _ => None,
        })
        .collect();
    if words.is_empty() {
        issues.push(Issue::warning("The thumbnail has no title."));
    }
    if !has_photos {
        issues.push(Issue::warning("No photos yet: add a photo to a question and it appears on the thumbnail."));
    }
    if let Some(&(_, size)) = words.first()
        && size < max_size * 0.5
    {
        issues.push(Issue::warning("The title is long, so its letters are small. A shorter title is read faster in a feed."));
    }
    // The ink of a word, without the spare room its box has on the right.
    let ink = |e: &Element, size: f32| (e.transform.x / w, e.transform.y / h, (e.transform.x + e.transform.width - size * 0.4) / w, (e.transform.y + e.transform.height) / h);
    for guide in guides(vertical) {
        let (gx1, gy1) = (guide.x + guide.width, guide.y + guide.height);
        let hits = |(x0, y0, x1, y1): (f32, f32, f32, f32)| x0 < gx1 && x1 > guide.x && y0 < gy1 && y1 > guide.y;
        if words.iter().any(|(e, size)| hits(ink(e, *size))) {
            issues.push(Issue::warning(if guide.cropped {
                "Part of the title would be cut off in Instagram's profile grid. Move it away from the top and bottom edges or shorten it.".to_owned()
            } else {
                "Part of the title sits under YouTube's duration badge (bottom right). Shorten the title.".to_owned()
            }));
        }
        let counter = |scene: &Scene| scene.elements.iter().any(|e| matches!(e.content, ElementKind::Timer(_)) && hits((e.transform.x / w, e.transform.y / h, (e.transform.x + e.transform.width) / w, (e.transform.y + e.transform.height) / h)));
        if counter(&thumb.scene) && !guide.cropped {
            issues.push(Issue::warning("The countdown ring sits under YouTube's duration badge."));
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> FontLibrary {
        let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        crate::fonts::load_fonts(&assets, &std::env::temp_dir())
    }

    fn template(id: &str) -> Template {
        wordpop_project::builtin::templates::all().into_iter().find(|t| t.id == id).unwrap()
    }

    fn row(word: &str, image: &str) -> Row {
        Row::from([("word".to_owned(), word.to_owned()), ("image".to_owned(), image.to_owned())])
    }

    fn levels(issues: &[Issue]) -> (usize, usize) {
        (issues.iter().filter(|i| i.level == Level::Error).count(), issues.iter().filter(|i| i.level == Level::Warning).count())
    }

    #[test]
    fn a_good_video_has_no_problems() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("a.png");
        std::fs::write(&photo, b"x").unwrap();
        for t in wordpop_project::builtin::templates::all() {
            let issues = check_video(&t, &[row("Pencil", &photo.to_string_lossy())], None, &mut fonts());
            assert_eq!(issues, vec![], "{}", t.name);
        }
    }

    #[test]
    fn photos_words_and_duplicates_are_checked() {
        let t = template("builtin.comic-pop");
        let issues = check_video(&t, &[row("Cat", "/nope/cat.png"), row("", ""), row("cat", "")], None, &mut fonts());
        let text: Vec<_> = issues.iter().map(|i| i.message.as_str()).collect();
        assert!(text.iter().any(|m| m.contains("“cat.png” was not found")), "{text:?}");
        assert!(text.contains(&"Question 2 has no word."));
        assert!(text.iter().any(|m| m.contains("appears more than once")));
        assert!(text.iter().any(|m| m.contains("Question 3 “cat” has no photo")));
        assert_eq!(levels(&issues), (2, 3));
        assert_eq!(levels(&check_video(&t, &[], None, &mut fonts())), (1, 0));
    }

    #[test]
    fn relative_photos_are_looked_up_in_the_images_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("cat.png"), b"x").unwrap();
        let t = template("builtin.comic-pop");
        assert_eq!(levels(&check_video(&t, &[row("Cat", "cat.png")], Some(dir.path()), &mut fonts())), (0, 0));
        assert_eq!(levels(&check_video(&t, &[row("Cat", "dog.png")], Some(dir.path()), &mut fonts())), (1, 0));
    }

    #[test]
    fn a_very_long_title_and_word_are_called_out() {
        let mut t = template("builtin.modern-minimal");
        for el in t.item.iter_mut().flat_map(|s| &mut s.elements).filter(|e| e.name == "Title") {
            if let ElementKind::Text(x) = &mut el.content {
                x.content = "What on earth is the name of this thing that people use to hold up their pants in winter when it is really cold outside and they want to stay warm all day long".to_owned();
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("a.png");
        std::fs::write(&photo, b"x").unwrap();
        let p = photo.to_string_lossy().into_owned();
        let issues = check_video(&t, &[row("Pneumonoultramicroscopicsilicovolcanoconiosis", &p)], None, &mut fonts());
        let text: Vec<_> = issues.iter().map(|i| i.message.as_str()).collect();
        assert!(text.iter().any(|m| m.starts_with("The title is long")), "{text:?}");
        assert!(text.iter().any(|m| m.contains("too long to show at a good size")), "{text:?}");
    }

    #[test]
    fn low_contrast_text_is_flagged_but_help_silences_it() {
        let mut t = template("builtin.modern-minimal");
        for el in t.item.iter_mut().flat_map(|s| &mut s.elements).filter(|e| e.name == "Title") {
            if let ElementKind::Text(x) = &mut el.content {
                x.style.color = Color::hex(0xF2F2F2);
            }
        }
        let flagged = contrast_issues(&t);
        assert_eq!(flagged.len(), 1);
        assert!(flagged[0].message.contains("“Title” text is hard to read"));
        for el in t.item.iter_mut().flat_map(|s| &mut s.elements).filter(|e| e.name == "Title") {
            if let ElementKind::Text(x) = &mut el.content {
                x.style.outline = Some(wordpop_core::Stroke { color: Color::BLACK, width: 4.0 });
            }
        }
        assert!(contrast_issues(&t).is_empty());
        assert!(contrast(Color::BLACK, Color::WHITE) > 20.0);
    }

    #[test]
    fn thumbnails_are_checked_against_the_apps_that_show_them() {
        let t = template("builtin.comic-pop");
        let build = |title: &str, vertical: bool| crate::build_thumbnail(&t, &[], title, &[], vertical, true, &mut fonts()).unwrap();
        let ok = check_thumbnail(&build("Only 1% can beat this quiz!", false), true, false, 150.0);
        assert!(ok.is_empty(), "{ok:?}");
        assert!(check_thumbnail(&build("Only 1% can beat this quiz!", true), true, true, 160.0).is_empty());
        let none = check_thumbnail(&build("", false), false, false, 150.0);
        assert_eq!(none.len(), 2);
        let long = "Can you name every single one of these twelve everyday kitchen objects in English without any help at all today";
        assert!(check_thumbnail(&build(long, false), true, false, 150.0).iter().any(|i| i.message.contains("letters are small")));
        assert_eq!(guides(true).len(), 2);
        assert_eq!(guides(false).len(), 1);
    }
}
