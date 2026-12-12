//! Project documents.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::audio::AudioClip;
use crate::scene::Scene;
use crate::time::{FrameRate, Millis};

/// Current on-disk schema version of `project.json`.
/// Bump together with a migration in `wordpop-project::migrate`.
pub const PROJECT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub fps: FrameRate,
}

impl Canvas {
    /// 1080×1920 at 30 fps — YouTube Shorts / Reels / TikTok.
    pub const VERTICAL_HD: Self = Self { width: 1080, height: 1920, fps: FrameRate::FPS_30 };
    /// 1920×1080 at 30 fps — YouTube and other landscape players.
    pub const HORIZONTAL_HD: Self = Self { width: 1920, height: 1080, fps: FrameRate::FPS_30 };
}

impl Default for Canvas {
    fn default() -> Self {
        Self::VERTICAL_HD
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VideoEncoder {
    /// Software H.264 (libx264). Best quality per bit.
    #[default]
    Libx264,
    /// Apple VideoToolbox hardware H.264. Much faster on Apple Silicon.
    VideoToolbox,
}

/// How a project is split into several output videos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SplitRule {
    /// One video containing every scene.
    #[default]
    Single,
    /// A new video every `count` items (an item = scenes sharing an `item_key`).
    /// Scenes without an item key (intro/outro) are repeated in every part.
    ItemsPerVideo { count: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportSettings {
    pub encoder: VideoEncoder,
    pub video_bitrate_kbps: u32,
    pub audio_bitrate_kbps: u32,
    /// Output file name without extension. Supports `{project}`, `{part}`
    /// and `{date}` tokens.
    pub file_name_pattern: String,
    pub split: SplitRule,
    /// Output directory; `None` uses the application default export folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub output_dir: Option<String>,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            encoder: VideoEncoder::Libx264,
            video_bitrate_kbps: 8_000,
            audio_bitrate_kbps: 192,
            file_name_pattern: "{project}-{part}".to_owned(),
            split: SplitRule::Single,
            output_dir: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Project {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    /// RFC 3339 timestamps.
    pub created_at: String,
    pub updated_at: String,
    pub canvas: Canvas,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub template_id: Option<String>,
    pub scenes: Vec<Scene>,
    /// Background music, positioned relative to the start of each video.
    #[serde(default)]
    pub music: Vec<AudioClip>,
    #[serde(default)]
    pub export: ExportSettings,
    #[serde(default)]
    pub archived: bool,
}

impl Project {
    /// Total duration of all scenes in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> Millis {
        self.scenes.iter().map(|s| s.duration_ms).sum()
    }

    #[must_use]
    pub fn scene(&self, id: &str) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }
}
