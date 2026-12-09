//! # wordpop-assets
//!
//! Discovery and bookkeeping of media files that live on disk.
//!
//! Four kinds of files are kept strictly apart (see `docs/ASSET_LIBRARY.md`):
//! built-in application assets (read-only, shipped in the bundle), the user
//! asset library, project-specific media (inside project bundles) and
//! generated output (exports, previews, caches).
//!
//! This crate deals with the first two: it scans library roots, extracts
//! metadata, caches it, generates thumbnails and watches for changes.

pub mod index;
pub mod kind;
pub mod layout;
pub mod metadata;
pub mod scanner;
pub mod thumbnails;
pub mod watcher;

pub use index::{AssetEntry, AssetIndex, AssetMeta, AssetStatus, FontFaceInfo};
pub use kind::AssetKind;
pub use layout::LibraryLayout;
pub use scanner::{ScanOptions, ScanSummary, Scanner};
pub use watcher::LibraryWatcher;

#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("I/O error at {path}: {source}")]
    Io { path: String, source: std::io::Error },
    #[error("invalid index file: {0}")]
    Index(String),
    #[error("filesystem watcher error: {0}")]
    Watch(String),
}

impl AssetError {
    pub fn io(path: &std::path::Path, source: std::io::Error) -> Self {
        Self::Io { path: path.display().to_string(), source }
    }
}

pub type Result<T> = std::result::Result<T, AssetError>;
