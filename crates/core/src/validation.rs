//! Structural validation of documents.
//!
//! Validation never mutates; it reports [`Issue`]s so the UI can show them
//! and the exporter can refuse to render broken projects.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::element::ElementKind;
use crate::project::Project;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Issue {
    pub severity: Severity,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scene_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub element_id: Option<String>,
}

/// Maximum canvas edge accepted by the renderer.
pub const MAX_CANVAS_EDGE: u32 = 4096;

/// Checks a project for structural problems.
#[must_use]
pub fn validate_project(project: &Project) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut push = |severity, message: String, scene_id: Option<&str>, element_id: Option<&str>| {
        issues.push(Issue {
            severity,
            message,
            scene_id: scene_id.map(str::to_owned),
            element_id: element_id.map(str::to_owned),
        });
    };

    let c = project.canvas;
    if c.width == 0 || c.height == 0 || c.width > MAX_CANVAS_EDGE || c.height > MAX_CANVAS_EDGE {
        push(Severity::Error, format!("Canvas size {}×{} is out of range", c.width, c.height), None, None);
    }
    if !c.width.is_multiple_of(2) || !c.height.is_multiple_of(2) {
        push(Severity::Error, "Canvas width and height must be even for H.264".to_owned(), None, None);
    }
    if c.fps.num == 0 || c.fps.den == 0 || c.fps.as_f64() > 120.0 {
        push(Severity::Error, "Frame rate must be between 1 and 120 fps".to_owned(), None, None);
    }
    if project.scenes.is_empty() {
        push(Severity::Error, "The project has no scenes".to_owned(), None, None);
    }

    let mut ids = HashSet::new();
    for scene in &project.scenes {
        let sid = Some(scene.id.as_str());
        if !ids.insert(scene.id.as_str()) {
            push(Severity::Error, format!("Duplicate scene id {}", scene.id), sid, None);
        }
        if scene.duration_ms == 0 {
            push(Severity::Error, format!("Scene “{}” has zero duration", scene.name), sid, None);
        }
        if scene.transition_in.duration_ms > scene.duration_ms {
            push(Severity::Warning, format!("Transition into “{}” is longer than the scene", scene.name), sid, None);
        }
        for el in &scene.elements {
            let eid = Some(el.id.as_str());
            if !ids.insert(el.id.as_str()) {
                push(Severity::Error, format!("Duplicate element id {}", el.id), sid, eid);
            }
            if el.transform.width <= 0.0 || el.transform.height <= 0.0 {
                push(Severity::Warning, format!("“{}” has an empty size", el.name), sid, eid);
            }
            if let ElementKind::Image(img) = &el.content
                && img.source.is_none()
                && el.visible
            {
                push(Severity::Warning, format!("Image slot “{}” in “{}” is empty", el.name, scene.name), sid, eid);
            }
        }
    }
    issues
}

/// Whether any issue is severe enough to block export.
#[must_use]
pub fn has_errors(issues: &[Issue]) -> bool {
    issues.iter().any(|i| i.severity == Severity::Error)
}
