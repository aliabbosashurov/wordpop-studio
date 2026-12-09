//! Schema versioning and migration of `project.json`.
//!
//! Each migration step upgrades a raw JSON document by exactly one version.
//! Documents are always migrated as untyped JSON *before* being deserialized,
//! so old files never need old Rust types.

use serde_json::Value;
use wordpop_core::{PROJECT_SCHEMA_VERSION, Project};

use crate::{ProjectError, Result};

type Step = fn(&mut Value);

/// `STEPS[n]` upgrades a document from version `n` to `n + 1`.
const STEPS: &[Step] = &[v0_to_v1];

/// Version 0 = pre-release files without `schemaVersion`; they lacked
/// `music`, `export` and `archived`, which now have serde defaults.
fn v0_to_v1(doc: &mut Value) {
    if let Some(obj) = doc.as_object_mut() {
        obj.entry("music").or_insert_with(|| Value::Array(Vec::new()));
        obj.entry("archived").or_insert(Value::Bool(false));
    }
}

/// Upgrades `doc` to the current schema and deserializes it.
pub fn migrate_project(mut doc: Value, origin: &str) -> Result<Project> {
    let found = doc.get("schemaVersion").and_then(Value::as_u64).map_or(0, |v| u32::try_from(v).unwrap_or(u32::MAX));
    if found > PROJECT_SCHEMA_VERSION {
        return Err(ProjectError::TooNew { path: origin.to_owned(), found, supported: PROJECT_SCHEMA_VERSION });
    }
    for step in &STEPS[found as usize..] {
        step(&mut doc);
    }
    if let Some(obj) = doc.as_object_mut() {
        obj.insert("schemaVersion".to_owned(), Value::from(PROJECT_SCHEMA_VERSION));
    }
    serde_json::from_value(doc).map_err(|e| ProjectError::Invalid { path: origin.to_owned(), message: e.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_cover_every_version() {
        assert_eq!(STEPS.len(), PROJECT_SCHEMA_VERSION as usize);
    }

    #[test]
    fn migrates_unversioned_documents() {
        let doc = serde_json::json!({
            "id": "p", "name": "Old", "createdAt": "x", "updatedAt": "x",
            "canvas": {"width": 1080, "height": 1920, "fps": {"num": 30, "den": 1}},
            "scenes": []
        });
        let p = migrate_project(doc, "test").unwrap();
        assert_eq!(p.schema_version, PROJECT_SCHEMA_VERSION);
        assert!(p.music.is_empty() && !p.archived);
    }

    #[test]
    fn refuses_newer_documents() {
        let doc = serde_json::json!({"schemaVersion": PROJECT_SCHEMA_VERSION + 1});
        assert!(matches!(migrate_project(doc, "x"), Err(ProjectError::TooNew { .. })));
    }
}
