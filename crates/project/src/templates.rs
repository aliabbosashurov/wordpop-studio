//! Template storage: built-ins (read-only) plus user templates on disk.

use std::path::{Path, PathBuf};

use serde_json::Value;
use wordpop_core::{TEMPLATE_FORMAT_VERSION, Template, new_id};

use crate::{ProjectError, Result, builtin, write_atomic};

/// Built-in + user templates. User templates are `<id>.json` files.
#[derive(Debug, Clone)]
pub struct TemplateStore {
    dir: PathBuf,
}

/// Parses and validates a template file, upgrading older formats.
pub fn parse_template(bytes: &[u8], origin: &str) -> Result<Template> {
    let invalid = |message: String| ProjectError::Invalid { path: origin.to_owned(), message };
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))?;
    let version = doc.get("formatVersion").and_then(Value::as_u64).unwrap_or(0);
    if version > u64::from(TEMPLATE_FORMAT_VERSION) {
        return Err(ProjectError::TooNew { path: origin.to_owned(), found: version as u32, supported: TEMPLATE_FORMAT_VERSION });
    }
    let template: Template = serde_json::from_value(doc).map_err(|e| invalid(e.to_string()))?;
    if template.item.is_empty() {
        return Err(invalid("a template needs at least one item scene".to_owned()));
    }
    if template.name.trim().is_empty() {
        return Err(invalid("template name is empty".to_owned()));
    }
    Ok(template)
}

impl TemplateStore {
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path_of(&self, id: &str) -> PathBuf {
        let safe: String = id.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '.' { c } else { '_' }).collect();
        self.dir.join(format!("{safe}.json"))
    }

    /// Built-in templates followed by valid user templates (sorted by name).
    pub fn list(&self) -> Vec<Template> {
        let mut user: Vec<Template> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .filter_map(|p| match std::fs::read(&p).map_err(|e| ProjectError::io(&p, e)).and_then(|b| parse_template(&b, &p.display().to_string())) {
                Ok(t) => Some(t),
                Err(err) => {
                    tracing::warn!(%err, "skipping invalid template");
                    None
                }
            })
            .map(|mut t| {
                t.builtin = false;
                t
            })
            .collect();
        user.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mut all = builtin::templates::all();
        all.extend(user);
        all
    }

    pub fn get(&self, id: &str) -> Result<Template> {
        self.list().into_iter().find(|t| t.id == id).ok_or_else(|| ProjectError::NotFound(format!("template {id}")))
    }

    /// Creates or overwrites a user template. Built-ins cannot be overwritten.
    pub fn save(&self, template: &Template) -> Result<Template> {
        if template.builtin || template.id.starts_with("builtin.") {
            return Err(ProjectError::Rejected("built-in templates are read-only; duplicate it first".to_owned()));
        }
        let mut t = template.clone();
        t.format_version = TEMPLATE_FORMAT_VERSION;
        let json = serde_json::to_vec_pretty(&t).map_err(|e| ProjectError::Rejected(e.to_string()))?;
        write_atomic(&self.path_of(&t.id), &json)?;
        Ok(t)
    }

    pub fn duplicate(&self, id: &str, new_name: Option<&str>) -> Result<Template> {
        let mut t = self.get(id)?;
        t.id = format!("user.{}", new_id());
        t.name = new_name.map_or_else(|| format!("{} copy", t.name), str::to_owned);
        t.builtin = false;
        self.save(&t)
    }

    pub fn rename(&self, id: &str, new_name: &str) -> Result<Template> {
        let mut t = self.get(id)?;
        if new_name.trim().is_empty() {
            return Err(ProjectError::Rejected("template name cannot be empty".to_owned()));
        }
        new_name.trim().clone_into(&mut t.name);
        self.save(&t)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        if id.starts_with("builtin.") {
            return Err(ProjectError::Rejected("built-in templates cannot be deleted".to_owned()));
        }
        let path = self.path_of(id);
        std::fs::remove_file(&path).map_err(|e| ProjectError::io(&path, e))
    }

    /// Imports a template file. A fresh id is assigned when it would clash
    /// with an existing template.
    pub fn import(&self, file: &Path) -> Result<Template> {
        let bytes = std::fs::read(file).map_err(|e| ProjectError::io(file, e))?;
        let mut t = parse_template(&bytes, &file.display().to_string())?;
        t.builtin = false;
        if t.id.starts_with("builtin.") || self.list().iter().any(|x| x.id == t.id) {
            t.id = format!("user.{}", new_id());
        }
        self.save(&t)
    }

    /// Writes a template to an arbitrary location (sharing / backup).
    pub fn export(&self, id: &str, file: &Path) -> Result<()> {
        let mut t = self.get(id)?;
        t.builtin = false;
        let json = serde_json::to_vec_pretty(&t).map_err(|e| ProjectError::Rejected(e.to_string()))?;
        write_atomic(file, &json)
    }
}
