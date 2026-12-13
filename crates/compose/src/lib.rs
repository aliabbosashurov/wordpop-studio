//! Turns a template and a list of questions into a renderable project.
//!
//! Preview and export both go through [`build_project`], so what you see in the
//! editor is what gets exported.

pub mod build;
pub mod checks;
pub mod cutout;
pub mod fonts;
pub mod thumbnail;

pub use build::{Row, build_project};
pub use thumbnail::{Follow, ThumbnailRender, build_thumbnail, follows, render_thumbnail, thumbnail_jpeg};
pub use checks::{Guide, Issue, Level, check_thumbnail, check_video, guides};
