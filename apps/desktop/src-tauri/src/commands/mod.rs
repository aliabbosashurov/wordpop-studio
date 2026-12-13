//! IPC commands exposed to the React frontend.
//!
//! Commands are thin: they validate input, call into the domain crates and
//! convert errors. Business logic lives in the `crates/` workspace members.

pub mod app;
pub mod assets;
pub mod checks;
pub mod export;
pub mod preview;
pub mod templates;
pub mod thumbnail;

use std::sync::Arc;

use crate::state::AppState;

/// State handle type injected into commands.
pub type Shared<'a> = tauri::State<'a, Arc<AppState>>;

/// Creates `dir` if needed, with a message the user can act on when that is not possible.
pub fn ensure_dir(dir: std::path::PathBuf) -> crate::error::CommandResult<std::path::PathBuf> {
    std::fs::create_dir_all(&dir).map_err(|e| format!("The folder “{}” is not usable: {e}", dir.display()))?;
    Ok(dir)
}

/// A rendered frame as the interface reads it: `width: u32 LE`, `height: u32 LE`, then the RGBA bytes.
/// Raw pixels avoid PNG encode/decode latency.
pub fn pack_frame(frame: &wordpop_graphics::Frame) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + frame.rgba().len());
    out.extend_from_slice(&frame.width().to_le_bytes());
    out.extend_from_slice(&frame.height().to_le_bytes());
    out.extend_from_slice(frame.rgba());
    out
}
