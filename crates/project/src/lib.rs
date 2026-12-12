//! # wordpop-project
//!
//! Everything about documents at rest: project bundles on disk, schema
//! migration, templates, reusable components and batch production from CSV.

pub mod batch;
pub mod builtin;
pub mod bundle;
pub mod components;
pub mod instantiate;
pub mod media;
pub mod migrate;
pub mod reflow;
pub mod split;
pub mod templates;

pub use bundle::{ProjectStore, ProjectSummary};
pub use instantiate::{DataRow, project_from_template, reapply_template, template_from_project};
pub use templates::TemplateStore;

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("I/O error at {path}: {source}")]
    Io { path: String, source: std::io::Error },
    #[error("invalid document {path}: {message}")]
    Invalid { path: String, message: String },
    #[error("{path} was created by a newer version of WordPop Studio (schema {found}, supported {supported})")]
    TooNew { path: String, found: u32, supported: u32 },
    #[error("not found: {0}")]
    NotFound(String),
    #[error("{0}")]
    Rejected(String),
    #[error("CSV error: {0}")]
    Csv(String),
}

impl ProjectError {
    pub fn io(path: &std::path::Path, source: std::io::Error) -> Self {
        Self::Io { path: path.display().to_string(), source }
    }
}

pub type Result<T> = std::result::Result<T, ProjectError>;

/// Current time as an RFC 3339 string.
#[must_use]
pub fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Writes `bytes` to `path` atomically (temp file in the same directory, then rename).
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ProjectError::io(parent, e))?;
    }
    let tmp = path.with_extension(format!("{}.tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("json")));
    std::fs::write(&tmp, bytes).map_err(|e| ProjectError::io(&tmp, e))?;
    std::fs::rename(&tmp, path).map_err(|e| ProjectError::io(path, e))
}

/// File-system friendly slug of a display name.
#[must_use]
pub fn slugify(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_alphanumeric() {
            slug.extend(ch.to_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-').to_owned();
    if slug.is_empty() { "untitled".to_owned() } else { slug.chars().take(48).collect() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn slugify_names() {
        assert_eq!(super::slugify("My Quiz #1!"), "my-quiz-1");
        assert_eq!(super::slugify("  ***  "), "untitled");
    }
}
