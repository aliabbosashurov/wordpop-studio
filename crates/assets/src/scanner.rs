//! Incremental library scanning.

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::AssetScope;

use crate::index::{AssetEntry, AssetIndex, AssetMeta, AssetStatus, INDEX_VERSION};
use crate::kind::AssetKind;
use crate::layout::LibraryLayout;
use crate::metadata::{AudioProbe, extract};
use crate::thumbnails::{font_thumbnail, image_thumbnail};

/// Files above this size are fingerprinted from their head and tail only.
const FULL_HASH_LIMIT: u64 = 16 * 1024 * 1024;
const PARTIAL_HASH_CHUNK: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub scope: AssetScope,
    /// Where thumbnails are written; `None` disables thumbnail generation.
    pub thumbnails_dir: Option<PathBuf>,
    /// Top-level folders (case-insensitive) that are not scanned.
    pub skip_folders: Vec<String>,
}

/// Counts of what changed during a scan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ScanSummary {
    pub added: u32,
    pub removed: u32,
    pub renamed: u32,
    pub updated: u32,
    pub unchanged: u32,
    pub invalid: u32,
}

pub struct Scanner {
    layout: LibraryLayout,
    options: ScanOptions,
    audio: Option<Arc<dyn AudioProbe>>,
}

/// A file found on disk before metadata extraction.
struct Found {
    rel: String,
    abs: PathBuf,
    kind: AssetKind,
    category: String,
    size: u64,
    modified_ms: u64,
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || name.ends_with(".tmp")
}

/// Content fingerprint: full BLAKE3 for normal files, head+tail+size for huge ones.
fn fingerprint(path: &Path, size: u64) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    if size <= FULL_HASH_LIMIT {
        std::io::copy(&mut file, &mut hasher)?;
    } else {
        use std::io::{Seek, SeekFrom};
        let mut buf = vec![0u8; PARTIAL_HASH_CHUNK as usize];
        file.read_exact(&mut buf)?;
        hasher.update(&buf);
        file.seek(SeekFrom::End(-(PARTIAL_HASH_CHUNK as i64)))?;
        file.read_exact(&mut buf)?;
        hasher.update(&buf);
        hasher.update(&size.to_le_bytes());
    }
    Ok(hasher.finalize().to_hex().to_string())
}

impl Scanner {
    #[must_use]
    pub fn new(layout: LibraryLayout, options: ScanOptions, audio: Option<Arc<dyn AudioProbe>>) -> Self {
        Self { layout, options, audio }
    }

    fn discover(&self) -> Vec<Found> {
        let root = self.layout.root();
        let walker = walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_entry(|e| {
            e.depth() == 0 || !is_hidden(&e.file_name().to_string_lossy())
        });
        let mut found = Vec::new();
        for entry in walker.filter_map(std::result::Result::ok) {
            if !entry.file_type().is_file() {
                continue;
            }
            let Some(rel) = self.layout.relative(entry.path()) else { continue };
            let parts: Vec<&str> = rel.split('/').collect();
            if parts.first().is_some_and(|f| self.options.skip_folders.iter().any(|s| s.eq_ignore_ascii_case(f))) {
                continue;
            }
            let Some(kind) = parts.first().and_then(|f| AssetKind::from_folder(f)) else { continue };
            let ext = entry.path().extension().and_then(|e| e.to_str()).unwrap_or_default();
            if parts.len() < 2 || !kind.accepts_extension(ext) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            let modified_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
            let category = if parts.len() > 2 { parts[1].to_ascii_lowercase() } else { String::new() };
            found.push(Found { abs: entry.path().to_path_buf(), rel, kind, category, size: meta.len(), modified_ms });
        }
        found
    }

    fn thumbnail_path(&self, entry: &AssetEntry) -> Option<PathBuf> {
        let dir = self.options.thumbnails_dir.as_ref()?;
        let is_vector = entry.file_name.to_ascii_lowercase().ends_with(".svg") || entry.file_name.to_ascii_lowercase().ends_with(".json");
        (entry.kind.has_thumbnail() && !is_vector && entry.status == AssetStatus::Ok).then(|| dir.join(format!("{}.png", entry.hash)))
    }

    fn ensure_thumbnail(&self, entry: &mut AssetEntry, abs: &Path) {
        let Some(dst) = self.thumbnail_path(entry) else {
            entry.thumbnail = None;
            return;
        };
        if !dst.is_file() {
            let result = match &entry.meta {
                AssetMeta::Font { faces } => faces
                    .first()
                    .ok_or_else(|| "font has no faces".to_owned())
                    .and_then(|f| font_thumbnail(abs, &f.family, f.weight, f.italic, &dst)),
                _ => image_thumbnail(abs, &dst),
            };
            if let Err(err) = result {
                tracing::warn!(path = %abs.display(), %err, "thumbnail generation failed");
                entry.thumbnail = None;
                return;
            }
        }
        entry.thumbnail = Some(dst.to_string_lossy().into_owned());
    }

    fn analyze(&self, f: &Found) -> AssetEntry {
        let file_name = f.abs.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (hash, status, meta) = match fingerprint(&f.abs, f.size) {
            Err(e) => (String::new(), AssetStatus::Invalid { reason: e.to_string() }, AssetMeta::None),
            Ok(hash) => {
                let needs_bytes = matches!(f.kind, AssetKind::Font | AssetKind::Template | AssetKind::Component)
                    || f.rel.to_ascii_lowercase().ends_with(".json");
                let data = if needs_bytes { std::fs::read(&f.abs).unwrap_or_default() } else { Vec::new() };
                let meta = if matches!(f.kind, AssetKind::Image | AssetKind::Background | AssetKind::Icon) && !needs_bytes {
                    image::ImageReader::open(&f.abs)
                        .and_then(|r| r.with_guessed_format())
                        .map_err(|e| e.to_string())
                        .and_then(|r| r.into_dimensions().map_err(|e| e.to_string()))
                        .map(|(width, height)| AssetMeta::Image { width, height })
                        .or_else(|e| if file_name.to_ascii_lowercase().ends_with(".svg") { Ok(AssetMeta::None) } else { Err(e) })
                } else {
                    extract(f.kind, &f.abs, &data, self.audio.as_deref())
                };
                match meta {
                    Ok(meta) => (hash, AssetStatus::Ok, meta),
                    Err(reason) => (hash, AssetStatus::Invalid { reason }, AssetMeta::None),
                }
            }
        };
        let mut entry = AssetEntry {
            id: wordpop_core::new_id(),
            kind: f.kind,
            category: f.category.clone(),
            scope: self.options.scope,
            path: f.rel.clone(),
            display_name: file_name.clone(),
            file_name,
            size_bytes: f.size,
            modified_ms: f.modified_ms,
            hash,
            status,
            meta,
            thumbnail: None,
            duplicate_of: None,
        };
        self.ensure_thumbnail(&mut entry, &f.abs);
        entry
    }

    /// Scans the library, reusing metadata from `previous` for files whose
    /// size and modification time are unchanged.
    #[must_use]
    pub fn scan(&self, previous: &AssetIndex) -> (AssetIndex, ScanSummary) {
        let found = self.discover();
        let mut summary = ScanSummary::default();

        let (reused, to_analyze): (Vec<&Found>, Vec<&Found>) = found.iter().partition(|f| {
            previous.entries.get(&f.rel).is_some_and(|old| {
                old.size_bytes == f.size
                    && old.modified_ms == f.modified_ms
                    && old.thumbnail.as_ref().is_none_or(|t| Path::new(t).is_file())
            })
        });

        let mut entries: BTreeMap<String, AssetEntry> = BTreeMap::new();
        for f in reused {
            let mut old = previous.entries[&f.rel].clone();
            old.duplicate_of = None;
            if old.thumbnail.is_none() {
                self.ensure_thumbnail(&mut old, &f.abs);
            }
            entries.insert(f.rel.clone(), old);
            summary.unchanged += 1;
        }

        let analyzed: Vec<AssetEntry> = to_analyze.par_iter().map(|f| self.analyze(f)).collect();
        let present: std::collections::HashSet<&str> = found.iter().map(|f| f.rel.as_str()).collect();
        let mut removed_by_hash: HashMap<String, &AssetEntry> = previous
            .entries
            .values()
            .filter(|e| !present.contains(e.path.as_str()))
            .map(|e| (e.hash.clone(), e))
            .collect();
        let removed_total = removed_by_hash.len();

        for mut entry in analyzed {
            if let Some(old) = previous.entries.get(&entry.path) {
                entry.id.clone_from(&old.id);
                summary.updated += 1;
            } else if let Some(old) = removed_by_hash.remove(&entry.hash).filter(|_| !entry.hash.is_empty()) {
                tracing::info!(from = %old.path, to = %entry.path, "asset renamed");
                entry.id.clone_from(&old.id);
                summary.renamed += 1;
            } else {
                summary.added += 1;
            }
            entries.insert(entry.path.clone(), entry);
        }
        summary.removed = u32::try_from(removed_total).unwrap_or(u32::MAX) - summary.renamed;

        finalize_names(&mut entries);
        summary.invalid = u32::try_from(entries.values().filter(|e| e.status != AssetStatus::Ok).count()).unwrap_or(u32::MAX);
        (AssetIndex { version: INDEX_VERSION, entries }, summary)
    }
}

/// Marks duplicate content and disambiguates colliding display names.
fn finalize_names(entries: &mut BTreeMap<String, AssetEntry>) {
    let mut first_by_hash: HashMap<String, String> = HashMap::new();
    let mut name_counts: HashMap<(crate::AssetKind, String), u32> = HashMap::new();
    for e in entries.values() {
        *name_counts.entry((e.kind, e.file_name.to_lowercase())).or_default() += 1;
    }
    for e in entries.values_mut() {
        if !e.hash.is_empty() {
            match first_by_hash.get(&e.hash) {
                Some(first) => e.duplicate_of = Some(first.clone()),
                None => {
                    first_by_hash.insert(e.hash.clone(), e.id.clone());
                }
            }
        }
        let collides = name_counts.get(&(e.kind, e.file_name.to_lowercase())).copied().unwrap_or(0) > 1;
        e.display_name = if collides {
            let folder = e.path.rsplit_once('/').map_or("", |(dir, _)| dir);
            format!("{} — {}", e.file_name, folder)
        } else {
            e.file_name.clone()
        };
    }
}
