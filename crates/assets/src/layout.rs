//! The on-disk layout of an asset library.

use std::path::{Path, PathBuf};

use crate::{AssetError, Result};

/// Sub-folders created in a fresh user library. Paths use `/` separators.
pub const USER_LIBRARY_FOLDERS: &[&str] = &[
    "Fonts/Heading",
    "Fonts/Body",
    "Fonts/Decorative",
    "Backgrounds/Solid",
    "Backgrounds/Gradients",
    "Backgrounds/Images",
    "Images",
    "Sounds/Timer",
    "Sounds/Countdown",
    "Sounds/Answer-Reveal",
    "Sounds/Transitions",
    "Sounds/General",
    "Music",
    "Icons",
    "Templates",
    "Components",
];

/// A library rooted at a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryLayout {
    root: PathBuf,
}

impl LibraryLayout {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Creates missing standard folders. Never touches existing files.
    pub fn ensure_structure(&self) -> Result<()> {
        for folder in USER_LIBRARY_FOLDERS {
            let dir = self.root.join(folder);
            std::fs::create_dir_all(&dir).map_err(|e| AssetError::io(&dir, e))?;
        }
        Ok(())
    }

    /// Folder where user-saved components are stored.
    #[must_use]
    pub fn components_dir(&self) -> PathBuf {
        self.root.join("Components")
    }

    /// Folder where user templates are stored.
    #[must_use]
    pub fn templates_dir(&self) -> PathBuf {
        self.root.join("Templates")
    }

    /// Converts an absolute path inside the library to a `/`-separated relative path.
    #[must_use]
    pub fn relative(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(&self.root).ok()?;
        let parts: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        (!parts.is_empty()).then(|| parts.join("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_structure_idempotently() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryLayout::new(dir.path());
        std::fs::create_dir_all(dir.path().join("Fonts/Heading")).unwrap();
        std::fs::write(dir.path().join("Fonts/Heading/keep.ttf"), b"x").unwrap();
        lib.ensure_structure().unwrap();
        lib.ensure_structure().unwrap();
        assert!(dir.path().join("Sounds/Answer-Reveal").is_dir());
        assert_eq!(std::fs::read(dir.path().join("Fonts/Heading/keep.ttf")).unwrap(), b"x");
        assert_eq!(lib.relative(&dir.path().join("Music/a.mp3")).as_deref(), Some("Music/a.mp3"));
    }
}
