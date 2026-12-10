//! Turns a template and a list of questions into a renderable project.
//!
//! Preview and export both go through [`build_project`], so what you see in the
//! editor is what gets exported.

pub mod build;
pub mod cutout;
pub mod fonts;

pub use build::{Row, build_project};
