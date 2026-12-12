//! Passes applied to every built-in template after its design is written: the hook, the quick
//! answer, the answer taking the countdown's place, and the flag and counter.


use wordpop_core::{
    Color, Easing, Fill, FontSpec,
    Stroke, Template, Transform, Transition, TransitionKind,
};

use super::kit::*;
use super::common::*;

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

/// Offsets inside the answer block (the word box is 140 px tall). Letters like p, y and g hang
/// below the box's baseline, so the underline and the pronunciation start well below the glyphs.
const UNDERLINE_DY: f32 = 148.0;
const PRONUNCIATION_DY: f32 = 170.0;
const ANSWER_BLOCK_H: f32 = PRONUNCIATION_DY + 110.0;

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
    let timer_h = question.elements.iter().find(|e| matches!(e.content, ElementKind::Timer(_))).map_or(220.0, |e| e.transform.height);
    let top = timer_y + (timer_h - ANSWER_BLOCK_H) / 2.0;
    if let Some(mut w) = word {
        w.transform.y = top;
        w.transform.height = 140.0;
        elements.push(w);
    }
    if let Some(mut u) = underline {
        u.transform.y = top + UNDERLINE_DY;
        elements.push(u);
    }
    if let Some(mut p) = pron {
        p.transform.y = top + PRONUNCIATION_DY;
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
        PIXEL_QUEST => (flag, 0.0, ring(0xFFD23F, 6.0), pill, 0xFFD23F, 0x0B0720, FontSpec::new("Press Start 2P", 400), 0.0),
        PAPER_CUT => (flag, 38.0, ring(0xFFF3E0, 6.0), pill, 0x264653, 0xFFF3E0, FontSpec::new("Fredoka", 700), 38.0),
        CUBISM => (flag, 0.0, ring(0x1B1713, 5.0), pill, 0x1B1713, 0xF6EEDA, FontSpec::new("Poppins", 800), 0.0),
        DADA => (flag, 0.0, ring(0x141414, 5.0), pill, 0x141414, 0xFFFFFF, FontSpec::new("Inter", 800), 0.0),
        FUTURISM => (flag, 0.0, ring(0xF2A900, 5.0), pill, 0xE63B2E, 0xF2E8D5, FontSpec::new("Poppins", 800), 0.0),
        POP_ART => (flag, 0.0, ring(0x111111, 6.0), pill, 0x111111, 0xFFD60A, FontSpec::new("Poppins", 800), 0.0),
        UKIYO_E => (flag, 8.0, ring(0x1D3B6E, 4.0), pill, 0x1D3B6E, 0xF7EEDA, FontSpec::new("Poppins", 700), 8.0),
        ANIME => (flag, 38.0, ring(0xFFFFFF, 6.0), pill, 0xFF5FA8, 0xFFFFFF, FontSpec::new("Poppins", 800), 38.0),
        ISOMETRIC => (flag, 14.0, ring(0x7A5AE0, 5.0), pill, 0x7A5AE0, 0xFFFFFF, FontSpec::new("Poppins", 800), 14.0),
        CLAYMATION => (flag, 38.0, ring(0xFFD23F, 6.0), pill, 0xFFD23F, 0x4A2370, FontSpec::new("Fredoka", 700), 38.0),
        COMIC_POP => (flag, 12.0, ring(0x111111, 6.0), pill, 0x111111, 0xFFE14D, FontSpec::new("Poppins", 800), 12.0),
        CINEMA => (flag, 38.0, ring(0xF2A93B, 5.0), pill, 0xF2A93B, 0x0B0907, FontSpec::new("Poppins", 700), 38.0),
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
