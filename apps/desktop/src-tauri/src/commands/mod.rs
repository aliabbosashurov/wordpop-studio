//! IPC commands exposed to the React frontend.
//!
//! Commands are thin: they validate input, call into the domain crates and
//! convert errors. Business logic lives in the `crates/` workspace members.

pub mod app;
pub mod assets;
pub mod export;
pub mod preview;
pub mod templates;

use std::sync::Arc;

use crate::state::AppState;

/// State handle type injected into commands.
pub type Shared<'a> = tauri::State<'a, Arc<AppState>>;
