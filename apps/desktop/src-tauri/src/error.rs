//! Errors returned to the frontend.

use serde::Serialize;

/// A command failure as seen by the UI: a human-readable message.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct CommandError(pub String);

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

macro_rules! from_error {
    ($($t:ty),* $(,)?) => {
        $(impl From<$t> for CommandError {
            fn from(e: $t) -> Self {
                tracing::warn!(error = %e, "command failed");
                Self(e.to_string())
            }
        })*
    };
}

from_error!(
    std::io::Error,
    serde_json::Error,
    tauri::Error,
    wordpop_project::ProjectError,
    wordpop_assets::AssetError,
    wordpop_media::MediaError,
    wordpop_graphics::GraphicsError,
    wordpop_rendering::RenderError,
);

impl From<String> for CommandError {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for CommandError {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

pub type CommandResult<T> = Result<T, CommandError>;
