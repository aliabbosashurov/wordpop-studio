//! Filesystem locations used by the application.
//!
//! ```text
//! ~/Library/Application Support/WordPop Studio/
//! ├── Assets/     user asset library (location configurable)
//! ├── Projects/   project bundles
//! ├── Cache/      asset index, thumbnails, render scratch space
//! ├── Previews/   generated preview stills
//! ├── Exports/    default export destination
//! ├── Logs/
//! └── settings.json
//! ```

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const APP_DIR_NAME: &str = "WordPop Studio";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppPaths {
    #[ts(type = "string")]
    pub support: PathBuf,
    /// Default user asset library (`Assets/`), before any custom override.
    #[ts(type = "string")]
    pub default_library: PathBuf,
    #[ts(type = "string")]
    pub projects: PathBuf,
    #[ts(type = "string")]
    pub cache: PathBuf,
    #[ts(type = "string")]
    pub previews: PathBuf,
    #[ts(type = "string")]
    pub default_exports: PathBuf,
    #[ts(type = "string")]
    pub logs: PathBuf,
    /// Read-only assets shipped with the application.
    #[ts(type = "string")]
    pub builtin_assets: PathBuf,
}

impl AppPaths {
    /// Standard locations below `~/Library/Application Support`.
    #[must_use]
    pub fn new(app_support_root: &Path, builtin_assets: PathBuf) -> Self {
        let support = app_support_root.join(APP_DIR_NAME);
        Self {
            default_library: support.join("Assets"),
            projects: support.join("Projects"),
            cache: support.join("Cache"),
            previews: support.join("Previews"),
            default_exports: support.join("Exports"),
            logs: support.join("Logs"),
            builtin_assets,
            support,
        }
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        for dir in [&self.support, &self.default_library, &self.projects, &self.cache, &self.previews, &self.default_exports, &self.logs] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    /// Deletes temporary working files from earlier sessions (cut-outs, preview
    /// sound mixes, render scratch, preview stills). The asset index, thumbnails
    /// and the compiled helper are kept so startup stays fast.
    pub fn clear_session_cache(&self) {
        for dir in [self.cache.join("cutouts"), self.cache.join("preview-audio"), self.render_scratch(), self.previews.clone()] {
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::create_dir_all(&dir);
        }
    }

    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.support.join("settings.json")
    }

    #[must_use]
    pub fn thumbnails(&self) -> PathBuf {
        self.cache.join("thumbnails")
    }

    #[must_use]
    pub fn render_scratch(&self) -> PathBuf {
        self.cache.join("render")
    }
}
