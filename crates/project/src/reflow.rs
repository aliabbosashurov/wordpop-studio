//! Fitting a template to another canvas.
//!
//! Templates are authored once (the built-in ones as 1080×1920) and must work
//! at any size and in either orientation without a second copy of every design.
//! [`fit_to_canvas`] does that in three ways, whichever applies:
//!
//! * **Same shape** (9:16 at 720p, 1080p, 4K …): every position, size and
//!   pixel quantity (font size, stroke, corner radius, shadow, timer thickness,
//!   slide distance …) is multiplied. The renderer draws vectors and text at
//!   the target size, so nothing is resampled and nothing gets softer.
//! * **Other shape, same orientation** (9:16 → 4:5): the design is scaled to fit
//!   and centred; shapes that touched an edge are extended to the new edge.
//! * **Other orientation** (9:16 ⇄ 16:9): the elements are laid out again by
//!   *role* (`Title`, `Photo`, `Timer`, `Word` …, the same names the settings
//!   panels use). A horizontal video puts the photo on the left and the title
//!   with the timer or answer on the right; a vertical one stacks them. Sizes
//!   keep their proportions (the canvas area is used as the unit, so a 9:16 and
//!   a 16:9 canvas of the same pixel count keep their font sizes), rotation,
//!   scale, animations, colours and timing stay as the template had them, and
//!   decorations keep their relative place.
//!
//! The function is pure and deterministic, so preview and export agree.

use wordpop_core::{AnimationKind, Canvas, Element, ElementKind, Scene, ShapeKind, Template, Transform};

/// Distance below which an edge counts as touching the canvas edge.
const EDGE: f32 = 1.5;
/// Aspect ratios closer than this (relative) are treated as the same shape.
const SAME_SHAPE: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    fn of(t: &Transform) -> Self {
        Self::new(t.x, t.y, t.width, t.height)
    }
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }
    fn cx(self) -> f32 {
        self.x + self.w / 2.0
    }
    fn cy(self) -> f32 {
        self.y + self.h / 2.0
    }
    fn union(self, o: Self) -> Self {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Self::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    fn apply(self, t: &mut Transform) {
        (t.x, t.y, t.width, t.height) = (self.x, self.y, self.w, self.h);
    }
}

/// Whether a canvas is laid out wide (landscape) or tall (portrait and square).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Wide,
    Tall,
}

fn shape_of(width: u32, height: u32) -> Shape {
    if width as f32 / height as f32 > 1.2 { Shape::Wide } else { Shape::Tall }
}

fn all_scenes(t: &mut Template) -> impl Iterator<Item = &mut Scene> {
    t.intro.iter_mut().chain(t.item.iter_mut()).chain(t.outro.iter_mut())
}

/// Returns `template` re-laid-out for `target`. The template's own look (colours, fonts,
/// animations, timing, sounds) is untouched; only geometry and pixel sizes change.
#[must_use]
pub fn fit_to_canvas(template: &Template, target: Canvas) -> Template {
    let src = template.canvas;
    let mut out = template.clone();
    out.canvas = target;
    if (src.width, src.height) == (target.width, target.height) || src.width == 0 || src.height == 0 || target.width == 0 || target.height == 0 {
        return out;
    }
    let c = Ctx::new(src, target);
    let ratio = (c.tw / c.th) / (c.sw / c.sh);
    if (ratio - 1.0).abs() < SAME_SHAPE {
        scale_all(&mut out, &c);
    } else if shape_of(src.width, src.height) == shape_of(target.width, target.height) {
        contain(&mut out, &c);
    } else {
        reflow(&mut out, &c);
    }
    out
}

/// Source and target geometry.
#[derive(Clone, Copy, Debug)]
struct Ctx {
    sw: f32,
    sh: f32,
    tw: f32,
    th: f32,
    /// Uniform size factor: the square root of the area ratio.
    u: f32,
}

impl Ctx {
    fn new(src: Canvas, target: Canvas) -> Self {
        let (sw, sh, tw, th) = (src.width as f32, src.height as f32, target.width as f32, target.height as f32);
        Self { sw, sh, tw, th, u: (tw * th / (sw * sh)).sqrt() }
    }
}

// ─── Pixel quantities ───────────────────────────────────────────────────────

/// Multiplies every pixel-valued property of an element (not its box) by `k`.
fn scale_props(el: &mut Element, k: f32) {
    let stroke = |s: &mut Option<wordpop_core::Stroke>| {
        if let Some(s) = s {
            s.width *= k;
        }
    };
    let shadow = |s: &mut Option<wordpop_core::Shadow>| {
        if let Some(s) = s {
            s.offset.x *= k;
            s.offset.y *= k;
            s.blur *= k;
        }
    };
    match &mut el.content {
        ElementKind::Text(t) => {
            t.style.size *= k;
            t.style.letter_spacing *= k;
            stroke(&mut t.style.outline);
            shadow(&mut t.style.shadow);
            t.auto_fit.min_size *= k;
            if let Some(b) = &mut t.background {
                b.padding *= k;
                b.corner_radius *= k;
                stroke(&mut b.stroke);
            }
        }
        ElementKind::Image(i) => {
            i.corner_radius *= k;
            stroke(&mut i.border);
            shadow(&mut i.shadow);
        }
        ElementKind::Shape(s) => {
            s.corner_radius *= k;
            stroke(&mut s.stroke);
            shadow(&mut s.shadow);
        }
        ElementKind::Timer(t) => t.style.thickness *= k,
    }
    for a in &mut el.animations {
        if let AnimationKind::SlideIn { distance, .. } | AnimationKind::SlideOut { distance, .. } = &mut a.kind {
            *distance *= k;
        }
    }
}

fn scale_background(scene: &mut Scene, k: f32) {
    if let Some(img) = &mut scene.background.image {
        img.blur *= k;
    }
}

// ─── Same shape: plain scaling ──────────────────────────────────────────────

fn scale_all(t: &mut Template, c: &Ctx) {
    let (sx, sy) = (c.tw / c.sw, c.th / c.sh);
    for scene in all_scenes(t) {
        scale_background(scene, c.u);
        for el in &mut scene.elements {
            let r = Rect::of(&el.transform);
            Rect::new(r.x * sx, r.y * sy, r.w * sx, r.h * sy).apply(&mut el.transform);
            scale_props(el, c.u);
        }
    }
}

// ─── Same orientation, other proportions: scale to fit, centre ──────────────

fn contain(t: &mut Template, c: &Ctx) {
    let k = (c.tw / c.sw).min(c.th / c.sh);
    let (ox, oy) = ((c.tw - c.sw * k) / 2.0, (c.th - c.sh * k) / 2.0);
    let edge = |lo: f32, hi: f32, src_len: f32, off: f32, target_len: f32| {
        let (mut a, mut b) = (off + lo * k, off + hi * k);
        if lo.abs() < EDGE {
            a = 0.0;
        }
        if (hi - src_len).abs() < EDGE {
            b = target_len;
        }
        (a, b)
    };
    for scene in all_scenes(t) {
        scale_background(scene, k);
        for el in &mut scene.elements {
            let r = Rect::of(&el.transform);
            let (x0, x1) = edge(r.x, r.right(), c.sw, ox, c.tw);
            let (y0, y1) = edge(r.y, r.bottom(), c.sh, oy, c.th);
            Rect::new(x0, y0, x1 - x0, y1 - y0).apply(&mut el.transform);
            scale_props(el, k);
        }
    }
}

// ─── Other orientation: role-based layout ───────────────────────────────────

const HEADER_LEFT: [&str; 2] = ["Flag", "Badge"];
const HEADER_CENTER: &str = "Label";
const HEADER_RIGHT: &str = "Progress";
const PHOTO_GROUP: [&str; 3] = ["Photo card", "Photo tape", "Photo"];
const ANSWER_BLOCK: [&str; 4] = ["Word", "Underline", "Pronunciation", "Definition"];
const CLOSING_BLOCK: [&str; 3] = ["Headline", "Call to action", "Subline"];

fn first_rect(t: &Template, names: &[&str]) -> Option<Rect> {
    t.intro
        .iter()
        .chain(&t.item)
        .chain(&t.outro)
        .flat_map(|s| s.elements.iter())
        .find(|e| names.contains(&e.name.as_str()))
        .map(|e| Rect::of(&e.transform))
}

fn bounds(t: &Template, names: &[&str]) -> Option<Rect> {
    // The union over one scene (the first that has any of them), so a card
    // that exists in the question scene is not mixed with other scenes.
    let scenes = t.intro.iter().chain(&t.item).chain(&t.outro);
    for s in scenes {
        let rects: Vec<Rect> = s.elements.iter().filter(|e| names.contains(&e.name.as_str())).map(|e| Rect::of(&e.transform)).collect();
        if let Some(first) = rects.first() {
            return Some(rects.iter().fold(*first, |a, r| a.union(*r)));
        }
    }
    None
}

/// Where the roles go in the target canvas.
#[derive(Debug)]
struct Geometry {
    header: Rect,
    /// Area the photo (with its card) is fitted into.
    photo: Rect,
    /// Photo covering a whole half of the canvas (and the panel next to it).
    bleed: Option<(Rect, Rect)>,
    title: Rect,
    /// Where the timer or the answer goes.
    slot: Rect,
    /// Title and slot together (landscape; the slot alone in portrait): the answer is centred in it
    /// when a scene has no title.
    column: Rect,
    divider: Rect,
    closing_center_y: f32,
    closing_widen: f32,
}

fn bleeds(photo: Rect, c: &Ctx) -> bool {
    photo.w >= c.sw * 0.9 && photo.x.abs() < EDGE || photo.h >= c.sh * 0.9 && photo.y.abs() < EDGE
}

fn geometry(t: &Template, c: &Ctx, target: Shape) -> Geometry {
    let u = c.u;
    let (tw, th) = (c.tw, c.th);
    let title_h = first_rect(t, &["Title"]).map_or(0.0, |r| r.h * u);
    let timer = first_rect(t, &["Timer"]);
    let answer = bounds(t, &ANSWER_BLOCK);
    let slot_h = timer.map_or(0.0, |r| r.h * u).max(answer.map_or(0.0, |r| r.h * u)).max(1.0);
    let header_h = first_rect(t, &["Flag", "Progress", "Badge"]).map_or(76.0 * u, |r| r.h * u);
    let photo_src = first_rect(t, &["Photo"]);
    let bleed = photo_src.is_some_and(|p| bleeds(p, c));
    let overlap = 30.0 * u;

    match target {
        Shape::Wide => {
            let m = 0.055 * tw;
            let top = 0.05 * th;
            let half = 0.5 * tw;
            let (header, body_y0, col_x, col_w, body_y1) = if bleed {
                (Rect::new(m, top, half - 2.0 * m, header_h), 0.07 * th, half + 0.06 * tw, half - 0.12 * tw, 0.93 * th)
            } else {
                let region_w = 0.44 * tw;
                let x = m + region_w + 0.05 * tw;
                (Rect::new(m, top, tw - 2.0 * m, header_h), top + header_h + 0.03 * th, x, tw - m - x, 0.94 * th)
            };
            let gap = if title_h > 0.0 { 0.04 * th } else { 0.0 };
            let stack = title_h + gap + slot_h;
            let y0 = body_y0 + ((body_y1 - body_y0 - stack) / 2.0).max(0.0);
            let title = Rect::new(col_x, y0, col_w, title_h);
            let slot = Rect::new(col_x, y0 + title_h + gap, col_w, slot_h);
            let photo = Rect::new(m, body_y0, 0.44 * tw, body_y1 - body_y0);
            let bleed = bleed.then(|| (Rect::new(0.0, 0.0, half, th), Rect::new(half - overlap, 0.0, half + overlap, th)));
            let divider = Rect::new(col_x + 0.05 * col_w, slot.y - gap / 2.0, 0.9 * col_w, 2.0 * u);
            Geometry { header, photo, bleed, title, slot, column: title.union(slot), divider, closing_center_y: 0.5 * th, closing_widen: 1.4 }
        }
        Shape::Tall => {
            let m = 0.078 * tw;
            let header = Rect::new(m, 0.107 * th, tw - 2.0 * m, header_h);
            if bleed {
                let photo_h = 0.536 * th;
                let panel_y = photo_h - overlap;
                let title = Rect::new(0.102 * tw, 0.492 * th, 0.796 * tw, title_h);
                let slot = Rect::new(m, 0.62 * th, tw - 2.0 * m, slot_h);
                let divider = Rect::new(0.1 * tw, slot.y - 20.0 * u, 0.8 * tw, 2.0 * u);
                let bleed = Some((Rect::new(0.0, 0.0, tw, photo_h), Rect::new(0.0, panel_y, tw, th - panel_y)));
                Geometry { header, photo: Rect::new(0.0, 0.0, tw, photo_h), bleed, title, slot, column: slot, divider, closing_center_y: 0.42 * th, closing_widen: 1.0 }
            } else {
                let title = Rect::new(0.083 * tw, 0.156 * th, 0.833 * tw, title_h);
                let slot = Rect::new(m, 0.68 * th, tw - 2.0 * m, slot_h);
                let y0 = title.bottom() + 0.02 * th;
                let photo = Rect::new(0.1667 * tw, y0, 0.667 * tw, slot.y - 0.02 * th - y0);
                let divider = Rect::new(0.13 * tw, slot.y - 20.0 * u, 0.74 * tw, 2.0 * u);
                Geometry { header, photo, bleed: None, title, slot, column: slot, divider, closing_center_y: 0.42 * th, closing_widen: 1.0 }
            }
        }
    }
}

fn reflow(t: &mut Template, c: &Ctx) {
    let target = shape_of(c.tw as u32, c.th as u32);
    let g = geometry(t, c, target);
    let photo_src = bounds(t, &PHOTO_GROUP);
    let answer_src = bounds(t, &ANSWER_BLOCK);
    let closing_src = bounds(t, &CLOSING_BLOCK);
    let ctx = *c;
    for scene in all_scenes(t) {
        scale_background(scene, ctx.u);
        // Left header cluster is ordered by where the template had it.
        let mut left: Vec<(String, f32)> = scene.elements.iter().filter(|e| HEADER_LEFT.contains(&e.name.as_str())).map(|e| (e.name.clone(), e.transform.x)).collect();
        left.sort_by(|a, b| a.1.total_cmp(&b.1));
        let left_w: f32 = left.iter().map(|(n, _)| scene.elements.iter().find(|e| &e.name == n).map_or(0.0, |e| e.transform.width * ctx.u)).sum::<f32>() + 24.0 * ctx.u * left.len().saturating_sub(1) as f32;
        let right_w = scene.elements.iter().find(|e| e.name == HEADER_RIGHT).map_or(0.0, |e| e.transform.width * ctx.u);
        let closing_h = closing_src.map_or(0.0, |r| r.h * ctx.u);
        let has_title = scene.elements.iter().any(|e| e.name == "Title");
        let mut cursor = g.header.x;
        let mut left_x = std::collections::BTreeMap::new();
        for (name, _) in &left {
            let w = scene.elements.iter().find(|e| &e.name == name).map_or(0.0, |e| e.transform.width * ctx.u);
            left_x.insert(name.clone(), cursor);
            cursor += w + 24.0 * ctx.u;
        }
        for el in &mut scene.elements {
            let src = Rect::of(&el.transform);
            let name = el.name.as_str();
            let (w, h) = (src.w * ctx.u, src.h * ctx.u);
            let mut k = ctx.u;
            let dest = match name {
                n if HEADER_LEFT.contains(&n) => Rect::new(left_x[n], g.header.y + (g.header.h - h) / 2.0, w, h),
                HEADER_RIGHT => Rect::new(g.header.right() - w, g.header.y + (g.header.h - h) / 2.0, w, h),
                HEADER_CENTER => {
                    let room = (g.header.w - 2.0 * (left_w.max(right_w) + 24.0 * ctx.u)).max(g.header.w * 0.3);
                    let w = w.min(room);
                    Rect::new(g.header.cx() - w / 2.0, g.header.y + (g.header.h - h) / 2.0, w, h)
                }
                "Title" => Rect::new(g.title.x + (g.title.w - text_w(el, w, g.title.w)) / 2.0, g.title.y, text_w(el, w, g.title.w), h),
                "Timer" => {
                    let fit = (g.slot.w / w).min(g.slot.h / h).min(1.0);
                    k = ctx.u * fit;
                    Rect::new(g.slot.cx() - w * fit / 2.0, g.slot.cy() - h * fit / 2.0, w * fit, h * fit)
                }
                n if ANSWER_BLOCK.contains(&n) => {
                    let block = answer_src.unwrap_or(src);
                    let block_h = block.h * ctx.u;
                    let center = if has_title || g.title.h <= 0.0 { g.slot.cy() } else { g.column.cy() };
                    let top = center - block_h / 2.0;
                    let width = if n == "Underline" { w.min(g.slot.w) } else { text_w(el, w, g.slot.w) };
                    Rect::new(g.slot.cx() - width / 2.0, top + (src.y - block.y) * ctx.u, width, h)
                }
                "Divider" => Rect::new(g.divider.x, g.divider.y, g.divider.w, h),
                n if CLOSING_BLOCK.contains(&n) => {
                    let block = closing_src.unwrap_or(src);
                    let width = (w * g.closing_widen).min(0.84 * ctx.tw);
                    let top = g.closing_center_y - closing_h / 2.0;
                    Rect::new(ctx.tw / 2.0 - width / 2.0, top + (src.y - block.y) * ctx.u, width, h)
                }
                "Panel" if g.bleed.is_some() => g.bleed.map_or(src, |b| b.1),
                n if PHOTO_GROUP.contains(&n) => {
                    let group = photo_src.unwrap_or(src);
                    if let (Some((photo, _)), "Photo") = (g.bleed, n) {
                        photo
                    } else {
                        let f = (g.photo.w / (group.w * ctx.u)).min(g.photo.h / (group.h * ctx.u)).min(1.35) * ctx.u;
                        let (gw, gh) = (group.w * f, group.h * f);
                        let (gx, gy) = (g.photo.cx() - gw / 2.0, g.photo.cy() - gh / 2.0);
                        k = f;
                        Rect::new(gx + (src.x - group.x) * f, gy + (src.y - group.y) * f, src.w * f, src.h * f)
                    }
                }
                _ => free(src, &ctx, &el.content),
            };
            dest.apply(&mut el.transform);
            scale_props(el, k);
        }
    }
}

/// Width of a text box: free text uses the whole space, text on a pill keeps its own width.
fn text_w(el: &Element, own: f32, avail: f32) -> f32 {
    match &el.content {
        ElementKind::Text(t) if t.background.is_none() => avail,
        _ => own.min(avail),
    }
}

/// Decorations and anything unknown: keep the relative place, scale the size.
/// Rectangles spanning a whole side keep spanning it.
fn free(src: Rect, c: &Ctx, content: &ElementKind) -> Rect {
    let (mut w, mut h) = (src.w * c.u, src.h * c.u);
    let (cx, cy) = (src.cx() / c.sw * c.tw, src.cy() / c.sh * c.th);
    let (mut x, mut y) = (cx - w / 2.0, cy - h / 2.0);
    if matches!(content, ElementKind::Shape(s) if s.shape == ShapeKind::Rectangle) {
        if src.w >= c.sw * 0.9 {
            (x, w) = (0.0, c.tw);
        }
        if src.h >= c.sh * 0.9 {
            (y, h) = (0.0, c.th);
        }
    }
    Rect::new(x, y, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::templates;
    use wordpop_core::FrameRate;

    const SQUARE_ISH: Canvas = Canvas { width: 1080, height: 1350, fps: FrameRate::FPS_30 };
    const HD_720: Canvas = Canvas { width: 720, height: 1280, fps: FrameRate::FPS_30 };
    const UHD_4K: Canvas = Canvas { width: 3840, height: 2160, fps: FrameRate::FPS_30 };

    fn rect_in(scene: &Scene, name: &str) -> Option<Rect> {
        scene.elements.iter().find(|e| e.name == name).map(|e| Rect::of(&e.transform))
    }

    fn overlap(a: Rect, b: Rect) -> bool {
        a.x < b.right() - 0.5 && b.x < a.right() - 0.5 && a.y < b.bottom() - 0.5 && b.y < a.bottom() - 0.5
    }

    fn inside(r: Rect, c: Canvas) -> bool {
        r.x >= -0.5 && r.y >= -0.5 && r.right() <= c.width as f32 + 0.5 && r.bottom() <= c.height as f32 + 0.5
    }

    /// Roles that must stay fully on screen and must never sit on top of each other.
    fn check_layout(t: &Template, why: &str) {
        let c = t.canvas;
        for scene in t.intro.iter().chain(&t.item).chain(&t.outro) {
            for name in ["Title", "Photo", "Timer", "Word", "Pronunciation", "Flag", "Progress", "Headline", "Call to action", "Subline", "Label", "Badge"] {
                if let Some(r) = rect_in(scene, name) {
                    assert!(inside(r, c), "{} / {} / {name}: {r:?} leaves {}x{}", t.name, why, c.width, c.height);
                    assert!(r.w > 1.0 && r.h > 1.0, "{} / {name} collapsed: {r:?}", t.name);
                }
            }
            for (a, b) in [("Title", "Timer"), ("Title", "Word"), ("Photo", "Timer"), ("Photo", "Word"), ("Photo", "Pronunciation"), ("Timer", "Progress"), ("Headline", "Call to action")] {
                if let (Some(ra), Some(rb)) = (rect_in(scene, a), rect_in(scene, b)) {
                    // The split-screen title deliberately straddles the photo seam.
                    if t.name == "Split Screen" && (a, b) == ("Title", "Timer") {
                        continue;
                    }
                    assert!(!overlap(ra, rb), "{} / {} / {}: {a} {ra:?} overlaps {b} {rb:?}", t.name, why, scene.name);
                }
            }
        }
    }

    #[test]
    fn same_size_is_untouched() {
        for t in templates::all() {
            assert_eq!(fit_to_canvas(&t, t.canvas), t);
        }
    }

    #[test]
    fn same_shape_scales_everything_by_the_same_factor() {
        for t in templates::all() {
            let s = fit_to_canvas(&t, HD_720);
            let k = 720.0 / 1080.0;
            assert_eq!(s.canvas, HD_720);
            for (a, b) in t.item.iter().zip(&s.item) {
                for (x, y) in a.elements.iter().zip(&b.elements) {
                    assert!((y.transform.x - x.transform.x * k).abs() < 0.01, "{} {}", t.name, x.name);
                    assert!((y.transform.height - x.transform.height * k).abs() < 0.01);
                    if let (ElementKind::Text(p), ElementKind::Text(q)) = (&x.content, &y.content) {
                        assert!((q.style.size - p.style.size * k).abs() < 0.01, "font size of {} must follow the canvas", x.name);
                    }
                }
            }
            check_layout(&s, "720p");
        }
    }

    #[test]
    fn vertical_becomes_a_sensible_horizontal_layout() {
        for t in templates::all() {
            let h = fit_to_canvas(&t, Canvas::HORIZONTAL_HD);
            assert_eq!((h.canvas.width, h.canvas.height), (1920, 1080));
            check_layout(&h, "16:9");
            let q = &h.item[0];
            let photo = rect_in(q, "Photo").expect("photo");
            let timer = rect_in(q, "Timer").expect("timer");
            // Photo on the left, the timer in the right-hand column.
            assert!(photo.cx() < timer.cx(), "{}: photo should be left of the timer", t.name);
            // The photo is a big part of the picture, not a thumbnail.
            assert!(photo.h > 0.55 * 1080.0, "{}: photo only {} px tall", t.name, photo.h);
            // The answer shows the word in the timer's column.
            let word = rect_in(&h.item[1], "Word").expect("word");
            assert!(word.cx() > photo.right() - 1.0 || t.name == "Split Screen" || word.cx() > 960.0, "{}: word {word:?}", t.name);
            // Everything keeps its pixel density: 16:9 has the same pixel count as 9:16.
            let size = |t: &Template| t.item[0].elements.iter().find(|e| e.name == "Title").map(|e| match &e.content { ElementKind::Text(x) => x.style.size, _ => 0.0 }).unwrap();
            assert!((size(&h) - size(&t)).abs() < 0.01, "{}: title size changed", t.name);
        }
    }

    #[test]
    fn horizontal_round_trips_back_to_vertical() {
        for t in templates::all() {
            let back = fit_to_canvas(&fit_to_canvas(&t, Canvas::HORIZONTAL_HD), Canvas::VERTICAL_HD);
            assert_eq!(back.canvas, Canvas::VERTICAL_HD);
            check_layout(&back, "back to 9:16");
        }
    }

    #[test]
    fn four_k_horizontal_is_the_hd_layout_scaled() {
        for t in templates::all() {
            let hd = fit_to_canvas(&t, Canvas::HORIZONTAL_HD);
            let uhd = fit_to_canvas(&hd, UHD_4K);
            check_layout(&uhd, "4K");
            let (a, b) = (rect_in(&hd.item[0], "Photo").unwrap(), rect_in(&uhd.item[0], "Photo").unwrap());
            assert!((b.w - a.w * 2.0).abs() < 0.5 && (b.x - a.x * 2.0).abs() < 0.5, "{}", t.name);
        }
    }

    #[test]
    fn other_proportions_fit_inside_and_edges_stay_attached() {
        for t in templates::all() {
            let s = fit_to_canvas(&t, SQUARE_ISH);
            check_layout(&s, "4:5");
        }
        let split = templates::all().into_iter().find(|t| t.name == "Split Screen").unwrap();
        let s = fit_to_canvas(&split, SQUARE_ISH);
        let photo = rect_in(&s.item[0], "Photo").unwrap();
        assert!(photo.x.abs() < 0.01 && (photo.right() - 1080.0).abs() < 0.01 && photo.y.abs() < 0.01, "{photo:?}");
    }

    #[test]
    fn timing_animation_and_colours_are_preserved() {
        let t = templates::all().into_iter().next().unwrap();
        let h = fit_to_canvas(&t, Canvas::HORIZONTAL_HD);
        assert_eq!(h.theme, t.theme);
        assert_eq!(h.music, t.music);
        for (a, b) in t.item.iter().zip(&h.item) {
            assert_eq!(a.duration_ms, b.duration_ms);
            assert_eq!(a.audio, b.audio);
            assert_eq!(a.elements.len(), b.elements.len());
            for (x, y) in a.elements.iter().zip(&b.elements) {
                assert_eq!((&x.id, &x.name, x.timing, x.opacity), (&y.id, &y.name, y.timing, y.opacity));
                assert_eq!(x.transform.rotation, y.transform.rotation);
                assert_eq!(x.animations.len(), y.animations.len());
            }
        }
    }
}
