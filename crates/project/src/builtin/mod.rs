//! Built-in templates and components, defined in code so they are
//! type-checked against the model. They are exported as JSON (see
//! `assets/templates/`) by `cargo run -p wordpop-project --example export_builtins`.

pub mod components;
pub mod kit;
pub mod templates;

mod art;
mod classic;
mod common;
mod crafted;
mod looks;
mod motion;
mod passes;
mod styles;
mod styles_a;
mod styles_b;
mod thumbnails;
