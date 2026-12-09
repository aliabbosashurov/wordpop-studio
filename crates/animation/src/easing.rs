//! Easing curves mapping linear progress `t ∈ [0, 1]` to eased progress.

use std::f32::consts::PI;

use wordpop_core::Easing;

/// Applies `easing` to `t`, clamping `t` into `[0, 1]` first.
#[must_use]
pub fn ease(easing: Easing, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match easing {
        Easing::Linear => t,
        Easing::EaseIn => t * t * t,
        Easing::EaseOut => 1.0 - (1.0 - t).powi(3),
        Easing::EaseInOut => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        }
        Easing::BackOut => {
            const C1: f32 = 1.701_58;
            const C3: f32 = C1 + 1.0;
            1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
        }
        Easing::ElasticOut => {
            if t == 0.0 || t == 1.0 {
                t
            } else {
                let c4 = (2.0 * PI) / 3.0;
                2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
            }
        }
        Easing::BounceOut => bounce_out(t),
    }
}

fn bounce_out(t: f32) -> f32 {
    const N1: f32 = 7.5625;
    const D1: f32 = 2.75;
    if t < 1.0 / D1 {
        N1 * t * t
    } else if t < 2.0 / D1 {
        let t = t - 1.5 / D1;
        N1 * t * t + 0.75
    } else if t < 2.5 / D1 {
        let t = t - 2.25 / D1;
        N1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / D1;
        N1 * t * t + 0.984_375
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Easing; 7] = [
        Easing::Linear,
        Easing::EaseIn,
        Easing::EaseOut,
        Easing::EaseInOut,
        Easing::BackOut,
        Easing::ElasticOut,
        Easing::BounceOut,
    ];

    #[test]
    fn every_curve_starts_at_zero_and_ends_at_one() {
        for e in ALL {
            assert!(ease(e, 0.0).abs() < 1e-5, "{e:?} at 0");
            assert!((ease(e, 1.0) - 1.0).abs() < 1e-5, "{e:?} at 1");
        }
    }

    #[test]
    fn clamps_out_of_range_input() {
        assert_eq!(ease(Easing::Linear, -2.0), 0.0);
        assert_eq!(ease(Easing::Linear, 7.0), 1.0);
    }

    #[test]
    fn back_out_overshoots() {
        assert!((0..100).map(|i| ease(Easing::BackOut, i as f32 / 100.0)).any(|v| v > 1.0));
    }
}
