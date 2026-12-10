//! Asset library service: scanning, indexing, importing and watching.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use wordpop_assets::metadata::AudioProbe;
use wordpop_assets::{AssetEntry, AssetIndex, AssetKind, LibraryLayout, ScanOptions, ScanSummary, Scanner};
use wordpop_core::AssetScope;

use crate::paths::AppPaths;

/// Resolves audio durations with FFprobe.
pub struct FfprobeAudio(pub PathBuf);

impl AudioProbe for FfprobeAudio {
    fn duration_ms(&self, path: &Path) -> Option<u32> {
        wordpop_media::probe(&self.0, path).ok().and_then(|i| i.duration_ms)
    }
}

/// In-memory view of both libraries.
#[derive(Default)]
pub struct LibrarySnapshot {
    pub user: AssetIndex,
    pub builtin: AssetIndex,
}

impl LibrarySnapshot {
    /// Built-in entries first, then user entries.
    #[must_use]
    pub fn all(&self) -> Vec<AssetEntry> {
        self.builtin.entries.values().chain(self.user.entries.values()).cloned().collect()
    }
}

fn index_file(paths: &AppPaths, name: &str) -> PathBuf {
    paths.cache.join(format!("asset-index-{name}.json"))
}

/// Scans the built-in and user libraries, updating `snapshot` and the cache.
pub fn scan_all(
    paths: &AppPaths,
    library_root: &Path,
    ffprobe: Option<&Path>,
    snapshot: &mut LibrarySnapshot,
) -> ScanSummary {
    let audio: Option<Arc<dyn AudioProbe>> = ffprobe.map(|p| Arc::new(FfprobeAudio(p.to_path_buf())) as Arc<dyn AudioProbe>);
    let thumbs = Some(paths.thumbnails());

    let user_layout = LibraryLayout::new(library_root);
    if let Err(err) = user_layout.ensure_structure() {
        tracing::warn!(%err, "could not create library folders");
    }
    let user_file = index_file(paths, "user");
    let previous = if snapshot.user.entries.is_empty() { AssetIndex::load_or_default(&user_file) } else { std::mem::take(&mut snapshot.user) };
    let (user, summary) = Scanner::new(
        user_layout,
        ScanOptions { scope: AssetScope::Library, thumbnails_dir: thumbs.clone(), skip_folders: Vec::new() },
        audio.clone(),
    )
    .scan(&previous);
    if let Err(err) = user.save(&user_file) {
        tracing::warn!(%err, "could not save asset index");
    }
    snapshot.user = user;

    let builtin_file = index_file(paths, "builtin");
    let previous = AssetIndex::load_or_default(&builtin_file);
    let (builtin, _) = Scanner::new(
        LibraryLayout::new(&paths.builtin_assets),
        ScanOptions { scope: AssetScope::Builtin, thumbnails_dir: thumbs, skip_folders: vec!["templates".into()] },
        audio,
    )
    .scan(&previous);
    if let Err(err) = builtin.save(&builtin_file) {
        tracing::warn!(%err, "could not save built-in asset index");
    }
    snapshot.builtin = builtin;
    summary
}

/// Destination folder (relative to the library) for an imported file.
#[must_use]
pub fn import_folder(kind: AssetKind, category: &str) -> Option<String> {
    let base = match kind {
        AssetKind::Font => "Fonts",
        AssetKind::Background => "Backgrounds",
        AssetKind::Image => return Some("Images".to_owned()),
        AssetKind::Sound => "Sounds",
        AssetKind::Music => return Some("Music".to_owned()),
        AssetKind::Icon => return Some("Icons".to_owned()),
        AssetKind::Template | AssetKind::Component => return None,
    };
    let category = category.trim();
    if category.is_empty() || category.contains(['/', '\\']) || category.starts_with('.') {
        return Some(format!("{base}/{}", match kind {
            AssetKind::Font => "Body",
            AssetKind::Background => "Images",
            _ => "General",
        }));
    }
    Some(format!("{base}/{category}"))
}

/// Copies `files` into the library folder for `kind`/`category`, skipping
/// unsupported extensions and never overwriting existing files.
/// Returns the destination paths of the copied files.
pub fn import_files(library_root: &Path, kind: AssetKind, category: &str, files: &[PathBuf]) -> std::io::Result<Vec<PathBuf>> {
    let Some(folder) = import_folder(kind, category) else { return Ok(Vec::new()) };
    let dir = library_root.join(folder);
    std::fs::create_dir_all(&dir)?;
    let mut copied = Vec::new();
    for src in files {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or_default();
        let Some(name) = src.file_name().and_then(|n| n.to_str()) else { continue };
        if !kind.accepts_extension(ext) || !src.is_file() {
            continue;
        }
        let (stem, dot_ext) = name.rsplit_once('.').map_or((name, String::new()), |(s, e)| (s, format!(".{e}")));
        let mut target = dir.join(name);
        let mut n = 2;
        while target.exists() {
            target = dir.join(format!("{stem}-{n}{dot_ext}"));
            n += 1;
        }
        std::fs::copy(src, &target)?;
        copied.push(target);
    }
    Ok(copied)
}

/// Opens `path` in Finder (`reveal` selects the item instead of opening it).
pub fn open_in_finder(path: &Path, reveal: bool) -> std::io::Result<()> {
    let mut cmd = Command::new("open");
    if reveal {
        cmd.arg("-R");
    }
    cmd.arg(path).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_imports_to_folders() {
        assert_eq!(import_folder(AssetKind::Font, "Heading").as_deref(), Some("Fonts/Heading"));
        assert_eq!(import_folder(AssetKind::Font, "../x").as_deref(), Some("Fonts/Body"));
        assert_eq!(import_folder(AssetKind::Sound, "Timer").as_deref(), Some("Sounds/Timer"));
        assert_eq!(import_folder(AssetKind::Music, "x").as_deref(), Some("Music"));
    }

    #[test]
    fn imports_without_overwriting_and_filters_extensions() {
        let lib = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        std::fs::write(src.path().join("a.ttf"), b"1").unwrap();
        std::fs::write(src.path().join("b.txt"), b"2").unwrap();
        let files = [src.path().join("a.ttf"), src.path().join("b.txt")];
        let first = import_files(lib.path(), AssetKind::Font, "Heading", &files).unwrap();
        let second = import_files(lib.path(), AssetKind::Font, "Heading", &files).unwrap();
        assert_eq!((first.len(), second.len()), (1, 1));
        assert!(lib.path().join("Fonts/Heading/a-2.ttf").is_file());
    }
}
