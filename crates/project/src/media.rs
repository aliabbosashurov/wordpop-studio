//! Importing media files into a project bundle.

use std::path::Path;

use wordpop_core::AssetRef;

use crate::bundle::{MEDIA_DIR, PROCESSED_DIR};
use crate::{ProjectError, Result};

fn hash_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path).map_err(|e| ProjectError::io(path, e))?;
    let mut hasher = blake3::Hasher::new();
    std::io::copy(&mut file, &mut hasher).map_err(|e| ProjectError::io(path, e))?;
    Ok(hasher.finalize().to_hex().to_string())
}

/// Copies `source` into `<bundle>/media/`, de-duplicating by content.
///
/// * Same name and content already present → reuse it.
/// * Same name, different content → store as `name-2.ext`, `name-3.ext`, ...
pub fn import_media(bundle: &Path, source: &Path) -> Result<AssetRef> {
    let hash = hash_file(source)?;
    let media = bundle.join(MEDIA_DIR);
    std::fs::create_dir_all(&media).map_err(|e| ProjectError::io(&media, e))?;
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ProjectError::Rejected(format!("unsupported file name {}", source.display())))?;
    let (stem, ext) = match file_name.rsplit_once('.') {
        Some((s, e)) => (s, format!(".{e}")),
        None => (file_name, String::new()),
    };
    for n in 1u32.. {
        let candidate = if n == 1 { file_name.to_owned() } else { format!("{stem}-{n}{ext}") };
        let target = media.join(&candidate);
        if target.exists() {
            if hash_file(&target)? == hash {
                return Ok(reference(&candidate, hash));
            }
            continue;
        }
        std::fs::copy(source, &target).map_err(|e| ProjectError::io(&target, e))?;
        return Ok(reference(&candidate, hash));
    }
    unreachable!("unbounded counter")
}

fn reference(file_name: &str, hash: String) -> AssetRef {
    AssetRef { content_hash: Some(hash), ..AssetRef::project(format!("{MEDIA_DIR}/{file_name}")) }
}

/// Path (inside the bundle) where a processed derivative of `original` is stored.
#[must_use]
pub fn processed_path(original: &AssetRef, suffix: &str) -> String {
    let stem = original.file_name().rsplit_once('.').map_or(original.file_name(), |(s, _)| s);
    format!("{PROCESSED_DIR}/{stem}-{suffix}.png")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_by_content() {
        let bundle = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let a = src.path().join("photo.jpg");
        std::fs::write(&a, b"one").unwrap();
        let r1 = import_media(bundle.path(), &a).unwrap();
        let r2 = import_media(bundle.path(), &a).unwrap();
        assert_eq!(r1.path, "media/photo.jpg");
        assert_eq!(r1, r2);
        std::fs::write(&a, b"two").unwrap();
        assert_eq!(import_media(bundle.path(), &a).unwrap().path, "media/photo-2.jpg");
    }
}
