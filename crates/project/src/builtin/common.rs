//! Pieces shared by every built-in design: ids, timings, sounds and small builders.

use std::collections::BTreeMap;

use wordpop_core::{
    AudioClip, Background, Color, Easing, Fill, GradientStop, ShapeKind, Transition, TransitionKind,
};

use super::kit::*;

pub const CLEAN_EDUCATIONAL: &str = "builtin.clean-educational";
pub const MODERN_MINIMAL: &str = "builtin.modern-minimal";
pub const PLAYFUL_VOCABULARY: &str = "builtin.playful-vocabulary";
pub const NEON_NIGHT: &str = "builtin.neon-night";
pub const BOLD_POSTER: &str = "builtin.bold-poster";
pub const SUNSET_GLOW: &str = "builtin.sunset-glow";
pub const MIDNIGHT_GOLD: &str = "builtin.midnight-gold";
pub const POLAROID: &str = "builtin.polaroid";
pub const SPLIT_SCREEN: &str = "builtin.split-screen";
pub const AURORA_GLASS: &str = "builtin.aurora-glass";
pub const CINEMA: &str = "builtin.cinema";
pub const PIXEL_QUEST: &str = "builtin.pixel-quest";
pub const PAPER_CUT: &str = "builtin.paper-cut";
pub const COMIC_POP: &str = "builtin.comic-pop";
pub const CUBISM: &str = "builtin.cubism";
pub const DADA: &str = "builtin.dada";
pub const FUTURISM: &str = "builtin.futurism";
pub const POP_ART: &str = "builtin.pop-art";
pub const UKIYO_E: &str = "builtin.ukiyo-e";
pub const ANIME: &str = "builtin.anime";
pub const ISOMETRIC: &str = "builtin.isometric";
pub const CLAYMATION: &str = "builtin.claymation";

/// Durations shared by the built-in quiz layouts (milliseconds).
pub(super) const QUESTION_MS: u32 = 4_000;
pub(super) const ANSWER_MS: u32 = 1_500;
pub(super) const OUTRO_MS: u32 = 3_000;
pub(super) const TIMER_START_MS: u32 = 300;
pub(super) const COUNTDOWN_MS: u32 = 3_000;

pub(super) fn sample() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("word".to_owned(), "Pencil".to_owned()),
        ("pronunciation".to_owned(), "/ˈpensəl/".to_owned()),
        ("definition".to_owned(), "A tool used for writing or drawing.".to_owned()),
    ])
}

pub(super) fn crossfade(ms: u32) -> Transition {
    Transition { kind: TransitionKind::Crossfade, duration_ms: ms, easing: Easing::EaseInOut }
}

pub(super) fn reveal_sound() -> AudioClip {
    let mut clip = AudioClip::new("Answer reveal", builtin_sound("answer-reveal/chime.wav"), 120);
    clip.volume = 0.8;
    clip
}

pub(super) fn whoosh() -> AudioClip {
    let mut clip = AudioClip::new("Transition", builtin_sound("transitions/whoosh-1.wav"), 0);
    clip.volume = 0.7;
    clip
}

pub(super) fn gradient(angle: f32, from: u32, mid: Option<u32>, to: u32) -> Background {
    let mut stops = vec![GradientStop { offset: 0.0, color: Color::hex(from) }];
    if let Some(m) = mid {
        stops.push(GradientStop { offset: 0.5, color: Color::hex(m) });
    }
    stops.push(GradientStop { offset: 1.0, color: Color::hex(to) });
    Background { fill: Fill::LinearGradient { angle, stops }, image: None }
}

/// A soft radial light: `color` at `strength` fading to nothing at the edge.
pub(super) fn glow(name: &str, x: f32, y: f32, d: f32, color: Color, strength: u8) -> wordpop_core::Element {
    shape(
        name,
        ShapeKind::Ellipse,
        rect(x, y, d, d),
        Some(Fill::RadialGradient {
            stops: vec![GradientStop { offset: 0.0, color: color.with_alpha(strength) }, GradientStop { offset: 1.0, color: color.with_alpha(0) }],
        }),
        None,
        0.0,
    )
}

