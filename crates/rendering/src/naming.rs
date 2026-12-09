//! Output file naming.

use std::path::{Path, PathBuf};

/// Expands `{project}`, `{part}` and `{date}` in `pattern`, sanitizes the
/// result for the filesystem and avoids overwriting existing files.
#[must_use]
pub fn output_path(dir: &Path, pattern: &str, project: &str, part: Option<usize>, date: &str) -> PathBuf {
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
    let mut candidate = dir.join(format!("{base}.mp4"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{base} ({n}).mp4"));
        n += 1;
    }
    candidate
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
}
