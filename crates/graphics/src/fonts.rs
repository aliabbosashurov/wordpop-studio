//! Font loading for the rasterizer.

use std::path::Path;

use cosmic_text::{FontSystem, SwashCache, fontdb};

/// Fonts available to the renderer: macOS system fonts plus every file
/// registered from the application and user font libraries.
///
/// Fonts are loaded into a private database; nothing is installed into the
/// operating system.
pub struct FontLibrary {
    pub(crate) system: FontSystem,
    pub(crate) swash: SwashCache,
}

impl FontLibrary {
    /// Creates a library containing the system fonts.
    #[must_use]
    pub fn with_system_fonts() -> Self {
        let mut system = FontSystem::new();
        system.db_mut().set_sans_serif_family("Helvetica Neue");
        Self { system, swash: SwashCache::new() }
    }

    /// Creates a library with no system fonts (deterministic tests).
    #[must_use]
    pub fn empty() -> Self {
        let system = FontSystem::new_with_locale_and_db("en-US".to_owned(), fontdb::Database::new());
        Self { system, swash: SwashCache::new() }
    }

    /// Registers a font file. Returns the number of faces loaded.
    pub fn load_file(&mut self, path: &Path) -> std::io::Result<usize> {
        let db = self.system.db_mut();
        let before = db.len();
        db.load_font_file(path)?;
        // Glyph outlines are keyed by face id, so stale cache entries are harmless.
        Ok(db.len() - before)
    }

    /// Registers the system's color emoji font, the one system font the app uses, so emoji in
    /// titles render. Returns whether it was found (it always is on macOS).
    pub fn load_emoji_font(&mut self) -> bool {
        const PATHS: [&str; 2] = ["/System/Library/Fonts/Apple Color Emoji.ttc", "/Library/Fonts/Apple Color Emoji.ttc"];
        PATHS.iter().any(|p| self.load_file(Path::new(p)).is_ok_and(|n| n > 0))
    }

    /// Registers font data held in memory (bundled fonts).
    pub fn load_data(&mut self, data: Vec<u8>) {
        self.system.db_mut().load_font_data(data);
    }

    /// Whether a face with this family name is available.
    #[must_use]
    pub fn has_family(&self, family: &str) -> bool {
        self.system.db().faces().any(|face| face.families.iter().any(|(name, _)| name.eq_ignore_ascii_case(family)))
    }

    /// Sorted, de-duplicated list of family names.
    #[must_use]
    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<String> =
            self.system.db().faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).filter(|n| !n.contains("Emoji")).collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// Number of loaded faces.
    #[must_use]
    pub fn face_count(&self) -> usize {
        self.system.db().len()
    }
}
