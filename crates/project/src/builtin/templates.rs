//! The built-in templates. Designs live in `classic`, `looks`, `crafted` and `art`; `passes` finishes each one.

use wordpop_core::{Template, Theme};

pub use super::art::*;
pub use super::classic::*;
pub use super::common::{
    ANIME, AURORA_GLASS, BOLD_POSTER, CINEMA, CLAYMATION, CLEAN_EDUCATIONAL, COMIC_POP, CUBISM, DADA, FUTURISM, ISOMETRIC,
    MIDNIGHT_GOLD, MODERN_MINIMAL, NEON_NIGHT, PAPER_CUT, PIXEL_QUEST, PLAYFUL_VOCABULARY, POLAROID, POP_ART, SPLIT_SCREEN,
    SUNSET_GLOW, UKIYO_E,
};
pub use super::crafted::*;
pub use super::looks::*;
pub use super::motion::*;
pub use super::passes::*;
pub use super::styles_a::*;
pub use super::styles_b::*;

/// The theme new user templates start from.
#[must_use]
pub fn default_theme() -> Theme {
    clean_educational().theme
}

/// Every built-in template, each with the shared passes applied.
#[must_use]
pub fn all() -> Vec<Template> {
    [clean_educational, modern_minimal, playful_vocabulary, neon_night, bold_poster, sunset_glow, midnight_gold, polaroid, split_screen, aurora_glass, cinema, pixel_quest, paper_cut, comic_pop, cubism, dada, futurism, pop_art, ukiyo_e, anime, isometric, claymation]
        .into_iter()
        .map(|design| design())
        .map(hook_first)
        .map(quick_answer)
        .map(continuous_answer)
        .map(add_hud)
        .map(add_motion)
        .map(link_thumbnail)
        .collect()
}

/// Remembers the look of the finished video (font, colours, background) in the template's thumbnail design, so a
/// thumbnail can later follow the changes the user makes to it.
fn link_thumbnail(mut template: Template) -> Template {
    let link = wordpop_core::ThumbnailLink::of(&template);
    if let Some(design) = template.thumbnail.as_mut() {
        design.link = link;
    }
    template
}
