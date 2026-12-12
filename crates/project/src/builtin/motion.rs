//! Ambient motion: what keeps a short video alive after its entrances are over.
//!
//! A quiz is mostly one still picture for several seconds, and a viewer who sees nothing move in the
//! first 1-3 s scrolls on. This pass runs last and adds quiet, endless movement: a slow push-in on the
//! photo, breathing lights, twinkling stars, drifting clouds, turning rays, a pulsing "follow" button.
//!
//! Motion must not jump when the question turns into its answer, so every effect continues where the
//! previous scene stopped: loops use periods that divide the question length, and drift and spin carry
//! their position over to the answer scene.

use wordpop_core::{Animation, AnimationAnchor, AnimationKind, Direction, Easing, Scene, Template};

use super::common::*;

fn ambient(kind: AnimationKind, ms: u32) -> Animation {
    Animation { kind, anchor: AnimationAnchor::Start, delay_ms: 0, duration_ms: ms, easing: Easing::Linear }
}

/// Visits every scene with how long the story has already run inside the same shot: the answer
/// continues the question, every other scene starts fresh.
fn each_scene(t: &mut Template, mut f: impl FnMut(&mut Scene, u32)) {
    let question_ms = t.item.first().map_or(0, |s| s.duration_ms);
    for s in &mut t.intro {
        f(s, 0);
    }
    for (i, s) in t.item.iter_mut().enumerate() {
        f(s, if i == 1 { question_ms } else { 0 });
    }
    for s in &mut t.outro {
        f(s, 0);
    }
}

/// Repeating pulse. Periods cycle through `periods` so neighbours are out of step.
fn pulse_named(t: &mut Template, names: &[&str], amount: f32, periods: &[u32]) {
    each_scene(t, |scene, _| {
        let dur = scene.duration_ms;
        for (i, el) in scene.elements.iter_mut().filter(|e| names.contains(&e.name.as_str())).enumerate() {
            el.animations.push(ambient(AnimationKind::Pulse { amount, period_ms: periods[i % periods.len()] }, dur));
        }
    });
}

/// Constant turning, `deg_per_s` degrees every second.
fn spin_named(t: &mut Template, names: &[&str], deg_per_s: f32) {
    each_scene(t, |scene, elapsed| {
        let dur = scene.duration_ms;
        for el in scene.elements.iter_mut().filter(|e| names.contains(&e.name.as_str())) {
            el.transform.rotation += deg_per_s * elapsed as f32 / 1000.0;
            el.animations.push(ambient(AnimationKind::Rotate { degrees: deg_per_s * dur as f32 / 1000.0 }, dur));
        }
    });
}

/// Constant sliding, `px_per_s` pixels every second towards `direction`.
fn drift_named(t: &mut Template, names: &[&str], direction: Direction, px_per_s: f32) {
    each_scene(t, |scene, elapsed| {
        let dur = scene.duration_ms;
        let distance = px_per_s * dur as f32 / 1000.0;
        for el in scene.elements.iter_mut().filter(|e| names.contains(&e.name.as_str())) {
            // Entrances end at rest, so the question arrives at the spot the answer then leaves from.
            let kind = if elapsed == 0 { AnimationKind::SlideIn { direction, distance } } else { AnimationKind::SlideOut { direction, distance } };
            el.animations.push(ambient(kind, dur));
        }
    });
}

/// A slow push-in on the photo and what is attached to it, continuing through the answer.
/// Skipped when small parts (tape, film holes, studs) sit on the photo's edge: they would not follow.
fn push_in(t: &mut Template) {
    const END: f32 = 1.04;
    let (Some(q), a) = (t.item.first().map(|s| s.duration_ms), t.item.get(1).map_or(0, |s| s.duration_ms)) else { return };
    if q == 0 || t.item[0].elements.iter().any(|e| e.name == "Photo tape") {
        return;
    }
    each_scene(t, |scene, elapsed| {
        if scene.name == "Complete" {
            return;
        }
        let dur = scene.duration_ms;
        let (from, to) = if elapsed == 0 { (1.0, END) } else { (END, END + (END - 1.0) * a as f32 / q as f32) };
        for el in scene.elements.iter_mut().filter(|e| e.name == "Photo" || e.name == "Photo card") {
            el.animations.push(ambient(AnimationKind::Zoom { from, to }, dur));
        }
    });
}

/// Finishing pass: gentle motion everywhere, more of it where the design invites it.
#[must_use]
pub fn add_motion(mut t: Template) -> Template {
    push_in(&mut t);
    // The "follow" button breathes on the closing screen, where it is the whole point.
    pulse_named(&mut t, &["Call to action"], 0.05, &[1000]);
    match t.id.as_str() {
        NEON_NIGHT | AURORA_GLASS | SUNSET_GLOW | MIDNIGHT_GOLD | CINEMA | POLAROID => {
            pulse_named(&mut t, &["Accent circle", "Teal circle"], 0.07, &[2000, 4000]);
        }
        PLAYFUL_VOCABULARY => {
            // Replaces the design's own confetti pulse, whose periods did not fit the scene length.
            each_scene(&mut t, |s, _| s.elements.iter_mut().filter(|e| e.name == "Confetti").for_each(|e| e.animations.clear()));
            pulse_named(&mut t, &["Confetti"], 0.14, &[2000, 1000, 4000, 2000, 1000]);
        }
        PIXEL_QUEST => {
            pulse_named(&mut t, &["Confetti"], 0.7, &[1000, 2000, 500, 4000]);
            drift_named(&mut t, &["Cloud"], Direction::Left, 34.0);
        }
        PAPER_CUT => {
            drift_named(&mut t, &["Cloud"], Direction::Right, 30.0);
            spin_named(&mut t, &["Confetti"], 16.0);
        }
        COMIC_POP => {
            spin_named(&mut t, &["Accent circle"], 8.0);
            pulse_named(&mut t, &["Confetti"], 0.3, &[1000, 2000]);
        }
        CUBISM => pulse_named(&mut t, &["Accent circle"], 0.05, &[4000, 2000, 4000, 2000]),
        DADA => {
            spin_named(&mut t, &["Teal circle"], 40.0);
            pulse_named(&mut t, &["Confetti"], 0.07, &[500, 1000, 2000]);
        }
        FUTURISM => {
            drift_named(&mut t, &["Cloud"], Direction::Left, 95.0);
            spin_named(&mut t, &["Confetti"], 20.0);
            pulse_named(&mut t, &["Accent circle"], 0.05, &[2000]);
        }
        POP_ART => pulse_named(&mut t, &["Confetti"], 0.25, &[1000, 2000]),
        UKIYO_E => {
            drift_named(&mut t, &["Cloud"], Direction::Right, 18.0);
            drift_named(&mut t, &["Petal"], Direction::Left, 55.0);
            spin_named(&mut t, &["Petal"], 40.0);
            pulse_named(&mut t, &["Confetti"], 0.5, &[1000, 2000, 500]);
            pulse_named(&mut t, &["Accent circle"], 0.05, &[2000]);
        }
        ANIME => {
            drift_named(&mut t, &["Cloud"], Direction::Right, 20.0);
            drift_named(&mut t, &["Petal"], Direction::Left, 60.0);
            spin_named(&mut t, &["Petal"], 50.0);
            pulse_named(&mut t, &["Confetti"], 0.55, &[1000, 500, 2000, 4000]);
            pulse_named(&mut t, &["Accent circle"], 0.04, &[2000]);
        }
        ISOMETRIC => {
            pulse_named(&mut t, &["Cloud"], 0.06, &[2000]);
            pulse_named(&mut t, &["Confetti"], 0.5, &[1000, 2000]);
        }
        CLAYMATION => pulse_named(&mut t, &["Confetti"], 0.06, &[2000, 1000, 4000]),
        _ => {}
    }
    t
}
