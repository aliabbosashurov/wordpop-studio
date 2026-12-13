//! Output file naming.

use std::path::{Path, PathBuf};

/// Expands `{project}`, `{part}` and `{date}` in `pattern`, sanitizes the
/// result for the filesystem and avoids overwriting existing files.
#[must_use]
pub fn output_path(dir: &Path, pattern: &str, project: &str, part: Option<usize>, date: &str) -> PathBuf {
    output_path_ext(dir, pattern, project, part, date, "mp4")
}

/// Like [`output_path`] for any file extension (thumbnails are `.jpg`).
#[must_use]
pub fn output_path_ext(dir: &Path, pattern: &str, project: &str, part: Option<usize>, date: &str, ext: &str) -> PathBuf {
    let part_label = part.map(|p| format!("part-{:02}", p + 1)).unwrap_or_default();
    let raw = pattern.replace("{project}", project).replace("{part}", &part_label).replace("{date}", date);
    let mut name: String = raw
        .chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '-' } else { c })
        .collect();
    while name.contains("--") {
        name = name.replace("--", "-");
    }
    let name = name.trim_matches(|c: char| c == '-' || c == '.' || c.is_whitespace());
    let base = if name.is_empty() { "wordpop-video" } else { name };
    let mut candidate = dir.join(format!("{base}.{ext}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{base} ({n}).{ext}"));
        n += 1;
    }
    candidate
}

/// The next free `prefix-001.ext` in `dir`: one more than the highest number already used there, or by a file
/// still waiting to be written (`pending`, e.g. queued exports). Numbers are never reused, even after a delete in the middle.
#[must_use]
pub fn next_numbered(dir: &Path, prefix: &str, ext: &str, pending: &[PathBuf]) -> PathBuf {
    let number_of = |path: &Path| -> Option<u32> {
        if path.extension()?.to_str()? != ext {
            return None;
        }
        path.file_stem()?.to_str()?.strip_prefix(prefix)?.strip_prefix('-')?.parse().ok()
    };
    let on_disk = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    let next = on_disk.chain(pending.iter().filter(|p| p.parent() == Some(dir)).cloned()).filter_map(|p| number_of(&p)).max().map_or(1, |n| n + 1);
    dir.join(format!("{prefix}-{next:03}.{ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_and_sanitizes() {
        let dir = tempfile::tempdir().unwrap();
        let p = output_path(dir.path(), "{project}-{part}", "Words: Day 1", None, "2026-12-09");
        assert_eq!(p.file_name().unwrap(), "Words- Day 1.mp4");
        let p = output_path(dir.path(), "{project}-{part}-{date}", "Quiz", Some(1), "2026-12-09");
        assert_eq!(p.file_name().unwrap(), "Quiz-part-02-2026-12-09.mp4");
        std::fs::write(&p, b"").unwrap();
        let again = output_path(dir.path(), "{project}-{part}-{date}", "Quiz", Some(1), "2026-12-09");
        assert_eq!(again.file_name().unwrap(), "Quiz-part-02-2026-12-09 (2).mp4");
    }

    #[test]
    fn numbers_continue_from_the_highest_used() {
        let dir = tempfile::tempdir().unwrap();
        let name = |p: PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(name(next_numbered(dir.path(), "video", "mp4", &[])), "video-001.mp4");
        for f in ["video-001.mp4", "video-004.mp4", "video-abc.mp4", "thumbnail-009.jpg", "video-007.mov"] {
            std::fs::write(dir.path().join(f), b"").unwrap();
        }
        assert_eq!(name(next_numbered(dir.path(), "video", "mp4", &[])), "video-005.mp4");
        assert_eq!(name(next_numbered(dir.path(), "thumbnail", "jpg", &[])), "thumbnail-010.jpg");
        let queued = [dir.path().join("video-006.mp4"), PathBuf::from("/elsewhere/video-099.mp4")];
        assert_eq!(name(next_numbered(dir.path(), "video", "mp4", &queued)), "video-007.mp4");
    }
}
