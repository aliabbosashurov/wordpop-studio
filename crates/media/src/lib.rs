//! # wordpop-media
//!
//! Thin, typed wrappers around the FFmpeg command-line tools.
//!
//! Business logic (what to render, when sounds play) never lives here: callers
//! hand over concrete, fully resolved descriptions ([`mix::MixClip`],
//! [`encode::EncodeSettings`]) and this crate turns them into processes.

pub mod encode;
pub mod locate;
pub mod mix;
pub mod probe;
pub mod verify;

pub use encode::{EncodeSettings, FrameSink};
pub use locate::{FfmpegTools, locate_tools};
pub use mix::{MixClip, render_mix};
pub use probe::{MediaInfo, probe};
pub use verify::{VerifyReport, verify_output};

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("FFmpeg was not found. Install it (e.g. `brew install ffmpeg`) or set its location in Settings.")]
    NotFound,
    #[error("failed to run {program}: {source}")]
    Spawn { program: String, source: std::io::Error },
    #[error("{program} failed: {message}")]
    Failed { program: String, message: String },
    #[error("could not parse {what}: {message}")]
    Parse { what: String, message: String },
    #[error("encoding was cancelled")]
    Cancelled,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, MediaError>;

/// Keeps the last `n` lines of a process's stderr for error messages.
pub(crate) fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}
