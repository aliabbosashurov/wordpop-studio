//! References from documents to media files.
//!
//! Documents never embed binary media. They point to files through an
//! [`AssetRef`], which records *where* the file lives (scope + relative path)
//! and optionally a content hash so that renamed or moved files can be
//! relocated automatically.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The root directory an [`AssetRef::path`] is relative to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AssetScope {
    /// Shipped with the application (read-only).
    Builtin,
    /// The user's asset library (`~/Library/Application Support/WordPop Studio/Assets`).
    Library,
    /// The `media/` directory inside the project bundle.
    Project,
    /// An absolute filesystem path (discouraged; not portable).
    Absolute,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AssetRef {
    pub scope: AssetScope,
    /// Path relative to the scope root, always using `/` separators.
    pub path: String,
    /// BLAKE3 hash (hex) of the file contents, used to relocate renamed files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub content_hash: Option<String>,
}

impl AssetRef {
    #[must_use]
    pub fn new(scope: AssetScope, path: impl Into<String>) -> Self {
        Self { scope, path: path.into(), content_hash: None }
    }

    #[must_use]
    pub fn project(path: impl Into<String>) -> Self {
        Self::new(AssetScope::Project, path)
    }

    #[must_use]
    pub fn library(path: impl Into<String>) -> Self {
        Self::new(AssetScope::Library, path)
    }

    /// File name component of the path.
    #[must_use]
    pub fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

/// Maps [`AssetRef`]s to filesystem paths.
///
/// Implementations may add smarter behavior (e.g. relocating renamed files by
/// content hash); the renderer only depends on this trait.
pub trait AssetResolver: Send + Sync {
    fn resolve(&self, asset: &AssetRef) -> Option<std::path::PathBuf>;
}

/// Plain root-directory resolver. Performs no filesystem access.
#[derive(Debug, Clone, Default)]
pub struct AssetRoots {
    pub builtin: Option<std::path::PathBuf>,
    pub library: Option<std::path::PathBuf>,
    pub project: Option<std::path::PathBuf>,
}

impl AssetRoots {
    /// Whether `path` is a safe relative path (no absolute prefix, no `..`).
    #[must_use]
    pub fn is_safe_relative(path: &str) -> bool {
        let p = std::path::Path::new(path);
        !path.is_empty()
            && p.components().all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir))
    }
}

impl AssetResolver for AssetRoots {
    fn resolve(&self, asset: &AssetRef) -> Option<std::path::PathBuf> {
        let root = match asset.scope {
            AssetScope::Absolute => return Some(std::path::PathBuf::from(&asset.path)),
            AssetScope::Builtin => self.builtin.as_ref(),
            AssetScope::Library => self.library.as_ref(),
            AssetScope::Project => self.project.as_ref(),
        }?;
        Self::is_safe_relative(&asset.path).then(|| root.join(&asset.path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        let roots = AssetRoots { library: Some("/lib".into()), ..AssetRoots::default() };
        assert!(roots.resolve(&AssetRef::library("../etc/passwd")).is_none());
        assert!(roots.resolve(&AssetRef::library("/etc/passwd")).is_none());
        assert_eq!(roots.resolve(&AssetRef::library("Fonts/a.ttf")).unwrap(), std::path::PathBuf::from("/lib/Fonts/a.ttf"));
        assert!(roots.resolve(&AssetRef::project("a.png")).is_none(), "no project root configured");
    }
}
