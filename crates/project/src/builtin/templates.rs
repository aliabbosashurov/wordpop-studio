//! The built-in templates. Designs live in `classic`, `looks` and `crafted`; `passes` finishes each one.

use wordpop_core::{Template, Theme};

pub use super::classic::*;
pub use super::common::{
    AURORA_GLASS, BLUEPRINT, BOLD_POSTER, CINEMA, CLEAN_EDUCATIONAL, MIDNIGHT_GOLD, MODERN_MINIMAL, NEON_NIGHT, PLAYFUL_VOCABULARY,
    POLAROID, SPLIT_SCREEN, SUNSET_GLOW,
};
pub use super::crafted::*;
pub use super::looks::*;
pub use super::passes::*;

/// The theme new user templates start from.
#[must_use]
pub fn default_theme() -> Theme {
    clean_educational().theme
}

/// Every built-in template, each with the shared passes applied.
#[must_use]
pub fn all() -> Vec<Template> {
    [clean_educational, modern_minimal, playful_vocabulary, neon_night, bold_poster, sunset_glow, midnight_gold, polaroid, split_screen, aurora_glass, blueprint, cinema]
        .into_iter()
        .map(|design| design())
        .map(hook_first)
        .map(quick_answer)
        .map(continuous_answer)
        .map(add_hud)
        .collect()
}
