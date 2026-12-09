//! Scene transition evaluation.

use wordpop_core::{Transition, TransitionKind};

use crate::easing::ease;

/// The state of an active transition at one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransitionFrame {
    pub kind: TransitionKind,
    /// Eased progress: 0 = only the outgoing scene, 1 = only the incoming one.
    pub progress: f32,
}

/// Returns the transition state at `scene_ms` into the incoming scene, or
/// `None` when no transition is in progress.
#[must_use]
pub fn transition_progress(transition: &Transition, scene_ms: f64) -> Option<TransitionFrame> {
    if !transition.is_active() {
        return None;
    }
    let linear = scene_ms / f64::from(transition.duration_ms);
    (linear < 1.0).then(|| TransitionFrame { kind: transition.kind, progress: ease(transition.easing, linear as f32) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordpop_core::Easing;

    #[test]
    fn active_only_within_duration() {
        let t = Transition { kind: TransitionKind::Crossfade, duration_ms: 400, easing: Easing::Linear };
        assert_eq!(transition_progress(&t, 0.0).unwrap().progress, 0.0);
        assert!((transition_progress(&t, 200.0).unwrap().progress - 0.5).abs() < 1e-6);
        assert!(transition_progress(&t, 400.0).is_none());
        assert!(transition_progress(&Transition::CUT, 0.0).is_none());
    }
}
