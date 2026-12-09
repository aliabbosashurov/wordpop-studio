//! Element animation evaluation.

use std::f32::consts::TAU;

use wordpop_core::{Animation, AnimationAnchor, AnimationKind, Direction, Element, Millis};

use crate::easing::ease;

/// How animations are interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EvalMode {
    /// Evaluate at the requested time (playback and export).
    #[default]
    Timeline,
    /// Show every element in its resting state: entrances complete, exits not
    /// started. Used while editing so elements never hide mid-animation.
    Settled,
}

/// A directional wipe in progress (`progress` 0 = hidden, 1 = fully shown).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reveal {
    pub direction: Direction,
    pub progress: f32,
}

/// Animated deltas applied on top of an element's resting transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementState {
    /// Translation in canvas pixels.
    pub offset_x: f32,
    pub offset_y: f32,
    /// Multiplier on the element's own scale.
    pub scale: f32,
    /// Degrees added to the element's own rotation.
    pub rotation: f32,
    /// Multiplier on the element's own opacity.
    pub opacity: f32,
    pub reveal: Option<Reveal>,
    /// Milliseconds since the element appeared (drives timers).
    pub local_ms: f64,
}

impl ElementState {
    const IDENTITY: Self =
        Self { offset_x: 0.0, offset_y: 0.0, scale: 1.0, rotation: 0.0, opacity: 1.0, reveal: None, local_ms: 0.0 };

    /// Whether the element would produce no visible pixels.
    #[must_use]
    pub fn is_invisible(&self) -> bool {
        self.opacity <= 0.001 || self.scale.abs() <= 0.0001 || self.reveal.is_some_and(|r| r.progress <= 0.0)
    }
}

/// Unit vector pointing in `direction` (canvas space, +y down).
#[must_use]
pub const fn direction_vector(direction: Direction) -> (f32, f32) {
    match direction {
        Direction::Left => (-1.0, 0.0),
        Direction::Right => (1.0, 0.0),
        Direction::Up => (0.0, -1.0),
        Direction::Down => (0.0, 1.0),
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Linear progress of `anim` at `local_ms` for an element visible `life_ms`.
fn linear_progress(anim: &Animation, local_ms: f64, life_ms: Millis) -> f64 {
    let (delay, dur) = (f64::from(anim.delay_ms), f64::from(anim.duration_ms));
    let start = match anim.anchor {
        AnimationAnchor::Start => delay,
        AnimationAnchor::End => f64::from(life_ms) - delay - dur,
    };
    if dur <= 0.0 {
        return if local_ms >= start { 1.0 } else { 0.0 };
    }
    ((local_ms - start) / dur).clamp(0.0, 1.0)
}

/// Evaluates `element` at `scene_ms` within a scene lasting `scene_duration_ms`.
///
/// Returns `None` when the element is outside its visible window or hidden.
#[must_use]
pub fn evaluate_element(element: &Element, scene_duration_ms: Millis, scene_ms: f64, mode: EvalMode) -> Option<ElementState> {
    if !element.visible {
        return None;
    }
    let (start, end) = element.timing.window(scene_duration_ms);
    let in_window = scene_ms >= f64::from(start) && scene_ms < f64::from(end);
    if mode == EvalMode::Timeline && !in_window {
        return None;
    }
    let life = end - start;
    let local_ms = (scene_ms - f64::from(start)).max(0.0);
    let mut state = ElementState { local_ms, ..ElementState::IDENTITY };

    for anim in &element.animations {
        let linear = match mode {
            EvalMode::Timeline => linear_progress(anim, local_ms, life) as f32,
            EvalMode::Settled if anim.kind.is_entrance() => 1.0,
            EvalMode::Settled => 0.0,
        };
        apply(&mut state, anim, linear, local_ms);
    }
    Some(state)
}

fn apply(state: &mut ElementState, anim: &Animation, linear: f32, local_ms: f64) {
    let e = ease(anim.easing, linear);
    match anim.kind {
        AnimationKind::FadeIn => state.opacity *= e.clamp(0.0, 1.0),
        AnimationKind::FadeOut => state.opacity *= (1.0 - e).clamp(0.0, 1.0),
        AnimationKind::ScaleIn { from } => state.scale *= lerp(from, 1.0, e),
        AnimationKind::ScaleOut { to } => state.scale *= lerp(1.0, to, e),
        AnimationKind::SlideIn { direction, distance } => {
            let (dx, dy) = direction_vector(direction);
            state.offset_x -= dx * distance * (1.0 - e);
            state.offset_y -= dy * distance * (1.0 - e);
        }
        AnimationKind::SlideOut { direction, distance } => {
            let (dx, dy) = direction_vector(direction);
            state.offset_x += dx * distance * e;
            state.offset_y += dy * distance * e;
        }
        AnimationKind::Zoom { from, to } => state.scale *= lerp(from, to, e),
        AnimationKind::Pop => {
            state.scale *= e.max(0.0);
            state.opacity *= (linear * 3.0).clamp(0.0, 1.0);
        }
        AnimationKind::Reveal { direction } => {
            let progress = e.clamp(0.0, 1.0);
            state.reveal = Some(Reveal {
                direction,
                progress: state.reveal.map_or(progress, |r| r.progress.min(progress)),
            });
        }
        AnimationKind::Rotate { degrees } => state.rotation += degrees * e,
        AnimationKind::Pulse { amount, period_ms } => {
            if linear > 0.0 && linear < 1.0 && period_ms > 0 {
                let phase = (local_ms / f64::from(period_ms)) as f32;
                state.scale *= 1.0 + amount * (1.0 - (phase * TAU).cos()) / 2.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordpop_core::{Easing, Fill, Transform};
    use wordpop_core::Color;

    fn element(animations: Vec<Animation>) -> Element {
        let mut el = Element::rectangle("r", Transform::rect(0.0, 0.0, 10.0, 10.0), Fill::solid(Color::BLACK), 0.0);
        el.animations = animations;
        el
    }

    #[test]
    fn fade_in_progresses_linearly() {
        let el = element(vec![Animation::entrance(AnimationKind::FadeIn, 0, 1000, Easing::Linear)]);
        let at = |t| evaluate_element(&el, 3000, t, EvalMode::Timeline).unwrap().opacity;
        assert!((at(0.0) - 0.0).abs() < 1e-6);
        assert!((at(500.0) - 0.5).abs() < 1e-6);
        assert!((at(2000.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn exit_animations_anchor_to_element_end() {
        let el = element(vec![Animation { easing: Easing::Linear, ..Animation::exit(AnimationKind::FadeOut, 1000) }]);
        let at = |t| evaluate_element(&el, 3000, t, EvalMode::Timeline).unwrap().opacity;
        assert!((at(1500.0) - 1.0).abs() < 1e-6);
        assert!((at(2500.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn hidden_outside_timing_window() {
        let el = element(vec![]).with_timing(1000, Some(500));
        assert!(evaluate_element(&el, 3000, 999.0, EvalMode::Timeline).is_none());
        assert!(evaluate_element(&el, 3000, 1000.0, EvalMode::Timeline).is_some());
        assert!(evaluate_element(&el, 3000, 1500.0, EvalMode::Timeline).is_none());
    }

    #[test]
    fn settled_mode_shows_resting_state() {
        let el = element(vec![
            Animation::entrance(AnimationKind::Pop, 200, 400, Easing::BackOut),
            Animation::exit(AnimationKind::FadeOut, 300),
        ])
        .with_timing(2000, None);
        let s = evaluate_element(&el, 3000, 0.0, EvalMode::Settled).unwrap();
        assert!((s.scale - 1.0).abs() < 1e-5 && (s.opacity - 1.0).abs() < 1e-5);
    }

    #[test]
    fn slide_in_starts_offset_against_direction() {
        let el = element(vec![Animation::entrance(
            AnimationKind::SlideIn { direction: Direction::Up, distance: 100.0 },
            0,
            1000,
            Easing::Linear,
        )]);
        let s = evaluate_element(&el, 3000, 0.0, EvalMode::Timeline).unwrap();
        assert!((s.offset_y - 100.0).abs() < 1e-5);
    }
}
