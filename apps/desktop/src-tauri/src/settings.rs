//! Persisted application settings.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::VideoEncoder;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BackgroundRemovalMode {
    /// Apple Vision foreground segmentation via the bundled helper (macOS 14+).
    #[default]
    Vision,
    /// A user-supplied command line, e.g. `rembg i {input} {output}`.
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct BackgroundRemovalSettings {
    pub mode: BackgroundRemovalMode,
    /// Command template with `{input}` and `{output}` placeholders.
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppSettings {
    /// Custom asset library location; `None` uses the default folder.
    #[ts(optional)]
    pub asset_library_dir: Option<String>,
    /// Default export folder; `None` uses `Exports/` in Application Support.
    #[ts(optional)]
    pub export_dir: Option<String>,
    /// Path to `ffmpeg` (or its folder); `None` auto-detects.
    #[ts(optional)]
    pub ffmpeg_path: Option<String>,
    pub default_template_id: String,
    pub default_fps: u32,
    pub default_encoder: VideoEncoder,
    pub default_video_bitrate_kbps: u32,
    /// Preview render scale relative to the canvas (0.25 – 1.0).
    pub preview_scale: f32,
    /// Autosave interval in seconds (0 disables autosave).
    pub autosave_interval_secs: u32,
    pub theme: ThemePreference,
    pub verify_exports: bool,
    /// Frame-rendering threads for export (0 = automatic).
    pub export_threads: u32,
    pub background_removal: BackgroundRemovalSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            asset_library_dir: None,
            export_dir: None,
            ffmpeg_path: None,
            default_template_id: wordpop_project::builtin::templates::CLEAN_EDUCATIONAL.to_owned(),
            default_fps: 30,
            default_encoder: VideoEncoder::Libx264,
            default_video_bitrate_kbps: 8_000,
            preview_scale: 0.5,
            autosave_interval_secs: 30,
            theme: ThemePreference::System,
            verify_exports: true,
            export_threads: 0,
            background_removal: BackgroundRemovalSettings::default(),
        }
    }
}

impl AppSettings {
    /// Loads settings; unreadable files fall back to defaults (and are logged).
    #[must_use]
    pub fn load(path: &Path) -> Self {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice::<Self>(&bytes)
                .inspect_err(|e| tracing::warn!(%e, "settings.json is invalid, using defaults"))
                .unwrap_or_default()
                .sanitized(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> wordpop_project::Result<()> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| wordpop_project::ProjectError::Rejected(e.to_string()))?;
        wordpop_project::write_atomic(path, &json)
    }

    /// Clamps values into supported ranges.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        self.default_fps = self.default_fps.clamp(12, 120);
        self.preview_scale = self.preview_scale.clamp(0.25, 1.0);
        self.default_video_bitrate_kbps = self.default_video_bitrate_kbps.clamp(1_000, 80_000);
        self.export_threads = self.export_threads.min(32);
        let blank = |v: Option<String>| v.filter(|s| !s.trim().is_empty());
        self.asset_library_dir = blank(self.asset_library_dir);
        self.export_dir = blank(self.export_dir);
        self.ffmpeg_path = blank(self.ffmpeg_path);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_and_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let s = AppSettings { preview_scale: 9.0, export_dir: Some("  ".into()), ..AppSettings::default() }.sanitized();
        assert_eq!(s.preview_scale, 1.0);
        assert!(s.export_dir.is_none());
        s.save(&path).unwrap();
        assert_eq!(AppSettings::load(&path), s);
        std::fs::write(&path, b"{\"defaultFps\": 60}").unwrap();
        assert_eq!(AppSettings::load(&path).default_fps, 60, "partial files keep defaults");
    }
}
