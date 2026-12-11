//! Builds the font set used by both preview and export.
//!
//! Only bundled fonts, the user's font library and the system emoji font are
//! loaded (no other system fonts), so a project looks identical on every Mac.

use std::path::Path;

use wordpop_graphics::FontLibrary;

fn collect(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| wordpop_assets::kind::FONT_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
        {
            out.push(path);
        }
    }
}

/// Loads every font below `<builtin>/fonts` and `<library>/Fonts`.
/// Unreadable files are skipped with a warning.
#[must_use]
pub fn load_fonts(builtin: &Path, library: &Path) -> FontLibrary {
    let mut fonts = FontLibrary::empty();
    let mut files = Vec::new();
    collect(&builtin.join("fonts"), &mut files);
    collect(&library.join("Fonts"), &mut files);
    for file in files {
        if let Err(err) = fonts.load_file(&file) {
            tracing::warn!(path = %file.display(), %err, "could not load font");
        }
    }
    if !fonts.load_emoji_font() {
        tracing::warn!("the color emoji font was not found; emoji will not be drawn");
    }
    fonts
}
