//! The question turns into its answer without anything jumping: every element that stays on screen
//! must be in the same pose in the last moment of the question and the first moment of the answer.

use wordpop_animation::{EvalMode, evaluate_element};
use wordpop_project::builtin::templates;

#[test]
fn ambient_motion_continues_into_the_answer() {
    for t in templates::all() {
        let (q, a) = (&t.item[0], &t.item[1]);
        let (mut checked, mut moving) = (0, 0);
        // The answer is a copy of the question's design plus its own word, underline and pronunciation;
        // the flag and counter are added at the end of both scenes.
        let own = |n: &str| ["Timer", "Flag", "Progress", "Word", "Underline", "Pronunciation"].contains(&n);
        let kept = q.elements.iter().filter(|e| !own(&e.name));
        for (qe, ae) in kept.zip(a.elements.iter().filter(|e| !own(&e.name))) {
            assert_eq!(qe.name, ae.name, "{}: answer no longer starts with the question's elements", t.name);
            let end = evaluate_element(qe, q.duration_ms, f64::from(q.duration_ms) - 1.0, EvalMode::Timeline);
            let start = evaluate_element(ae, a.duration_ms, 0.0, EvalMode::Timeline);
            let (Some(e), Some(s)) = (end, start) else { continue };
            let pose = |st: &wordpop_animation::ElementState, el: &wordpop_core::Element| (st.offset_x, st.offset_y, st.scale, st.rotation + el.transform.rotation);
            let (p, r) = (pose(&e, qe), pose(&s, ae));
            let close = |x: f32, y: f32, tol: f32| (x - y).abs() <= tol;
            assert!(
                close(p.0, r.0, 0.5) && close(p.1, r.1, 0.5) && close(p.2, r.2, 0.002) && close(p.3, r.3, 0.3),
                "{} / {}: pose jumps at the cut: {p:?} -> {r:?}",
                t.name,
                qe.name
            );
            checked += 1;
            moving += usize::from(!qe.animations.is_empty() && qe.animations.iter().any(|x| matches!(x.kind, wordpop_core::AnimationKind::Rotate { .. } | wordpop_core::AnimationKind::SlideIn { .. } | wordpop_core::AnimationKind::Zoom { .. })));
        }
        assert!(checked > 0, "{}: nothing compared", t.name);
        eprintln!("{}: {checked} elements compared, {moving} with drift, spin or zoom", t.name);
    }
}
