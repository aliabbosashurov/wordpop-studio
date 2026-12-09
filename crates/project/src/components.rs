//! Component storage: built-in presets plus user-saved components.

use std::path::PathBuf;

use wordpop_core::component::ComponentCategory;
use wordpop_core::{ComponentDef, Element, new_id};

use crate::{ProjectError, Result, builtin, write_atomic};

#[derive(Debug, Clone)]
pub struct ComponentStore {
    dir: PathBuf,
}

impl ComponentStore {
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn list(&self) -> Vec<ComponentDef> {
        let mut all = builtin::components::all();
        let mut user: Vec<ComponentDef> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .filter_map(|p| {
                let parsed = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<ComponentDef>(&b).ok());
                if parsed.is_none() {
                    tracing::warn!(path = %p.display(), "skipping invalid component");
                }
                parsed
            })
            .map(|mut c| {
                c.builtin = false;
                c
            })
            .collect();
        user.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        all.extend(user);
        all
    }

    /// Saves `elements` as a new custom component.
    pub fn save(&self, name: &str, elements: Vec<Element>) -> Result<ComponentDef> {
        if elements.is_empty() {
            return Err(ProjectError::Rejected("select at least one element to save as a component".to_owned()));
        }
        let def = ComponentDef {
            id: format!("user.{}", new_id()),
            name: if name.trim().is_empty() { "Custom component".to_owned() } else { name.trim().to_owned() },
            category: ComponentCategory::Custom,
            builtin: false,
            elements,
        };
        let json = serde_json::to_vec_pretty(&def).map_err(|e| ProjectError::Rejected(e.to_string()))?;
        write_atomic(&self.dir.join(format!("{}.json", def.id)), &json)?;
        Ok(def)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        if !id.starts_with("user.") || id.contains(['/', '\\']) {
            return Err(ProjectError::Rejected("only custom components can be deleted".to_owned()));
        }
        let path = self.dir.join(format!("{id}.json"));
        std::fs::remove_file(&path).map_err(|e| ProjectError::io(&path, e))
    }
}
