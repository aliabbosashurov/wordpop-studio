//! Pre-export checks: nothing is rendered unless every asset resolves.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::validation::{Severity, validate_project};
use wordpop_core::{AssetRef, AssetResolver, ElementKind, Project};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreflightReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl PreflightReport {
    #[must_use]
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Every asset referenced by `scene_indices` of `project` (plus music).
fn referenced_assets(project: &Project, scene_indices: &[usize]) -> Vec<(String, AssetRef)> {
    let mut out = Vec::new();
    for &i in scene_indices {
        let Some(scene) = project.scenes.get(i) else { continue };
        if let Some(bg) = &scene.background.image {
            out.push((format!("background of “{}”", scene.name), bg.source.clone()));
        }
        for el in scene.elements.iter().filter(|e| e.visible) {
            match &el.content {
                ElementKind::Image(img) => {
                    if let Some(src) = &img.source {
                        out.push((format!("image “{}” in “{}”", el.name, scene.name), src.clone()));
                    }
                }
                ElementKind::Timer(t) => {
                    for s in [&t.sounds.tick, &t.sounds.finish].into_iter().flatten() {
                        out.push((format!("timer sound in “{}”", scene.name), s.clone()));
                    }
                }
                ElementKind::Text(_) | ElementKind::Shape(_) => {}
            }
        }
        for clip in scene.audio.iter().filter(|c| !c.muted) {
            out.push((format!("sound “{}” in “{}”", clip.name, scene.name), clip.source.clone()));
        }
    }
    for clip in project.music.iter().filter(|c| !c.muted) {
        out.push((format!("music “{}”", clip.name), clip.source.clone()));
    }
    out
}

/// Validates the subset of `project` that will be exported.
#[must_use]
pub fn preflight(project: &Project, scene_indices: &[usize], resolver: &dyn AssetResolver) -> PreflightReport {
    let mut report = PreflightReport::default();
    let included: BTreeSet<&str> = scene_indices.iter().filter_map(|&i| project.scenes.get(i)).map(|s| s.id.as_str()).collect();
    for issue in validate_project(project) {
        if issue.scene_id.as_deref().is_some_and(|id| !included.contains(id)) {
            continue;
        }
        match issue.severity {
            Severity::Error => report.errors.push(issue.message),
            Severity::Warning => report.warnings.push(issue.message),
        }
    }
    if scene_indices.is_empty() {
        report.errors.push("Nothing to export: no scenes selected".to_owned());
    }
    let mut seen = BTreeSet::new();
    for (what, asset) in referenced_assets(project, scene_indices) {
        let ok = resolver.resolve(&asset).is_some_and(|p| p.is_file());
        if !ok && seen.insert(asset.path.clone()) {
            report.errors.push(format!("Missing file {} ({what})", asset.path));
        }
    }
    report
}
