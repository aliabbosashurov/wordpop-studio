//! Video export: enqueues the project on the shared render queue.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use wordpop_core::Template;
use wordpop_rendering::{ExportJob, naming};

use super::Shared;
use super::templates::build_project;
use crate::state::AppState;
use crate::error::CommandResult;

/// Queues one video for the design and entry. Progress arrives through the
/// `export-job` event.
#[tauri::command]
pub fn export_video(state: Shared, template: Template, rows: Vec<BTreeMap<String, String>>, file_name: Option<String>, output_dir: Option<String>) -> CommandResult<ExportJob> {
    if rows.is_empty() {
        return Err("Add at least one question first".into());
    }
    let first = rows[0].get("word").filter(|w| !w.trim().is_empty()).cloned().unwrap_or_else(|| template.name.clone());
    let name = if rows.len() > 1 { format!("{first} +{}", rows.len() - 1) } else { first };
    let dir = resolve_dir(&state, output_dir)?;
    Ok(enqueue(&state, &template, &name, &rows, None, file_name.as_deref(), &dir, "Video"))
}

/// Queues one video per row (CSV batch). Rows are processed one after another.
#[tauri::command]
pub fn export_batch(state: Shared, template: Template, rows: Vec<BTreeMap<String, String>>, images_dir: Option<String>, file_name: Option<String>, output_dir: Option<String>) -> CommandResult<Vec<ExportJob>> {
    if rows.is_empty() {
        return Err("There are no entries to export".into());
    }
    let dir = images_dir.map(PathBuf::from);
    let out_dir = resolve_dir(&state, output_dir)?;
    // Every video needs its own file: a custom name without {project} or {n} gets the number appended.
    let pattern = file_name.filter(|p| !p.trim().is_empty()).map(|p| if p.contains("{project}") || p.contains("{n}") { p } else { format!("{p} {{n}}") });
    let total = rows.len();
    Ok(rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let name = row.get("word").filter(|w| !w.trim().is_empty()).cloned().unwrap_or_else(|| format!("{}-{}", template.name, i + 1));
            let pattern = pattern.as_ref().map(|p| p.replace("{n}", &(i + 1).to_string()));
            enqueue(&state, &template, &name, std::slice::from_ref(row), dir.as_deref(), pattern.as_deref(), &out_dir, &format!("{} of {total}", i + 1))
        })
        .collect())
}

fn resolve_dir(state: &AppState, requested: Option<String>) -> CommandResult<PathBuf> {
    super::ensure_dir(state.output_dir(requested.as_deref()))
}

#[allow(clippy::too_many_arguments)]
fn enqueue(state: &AppState, template: &Template, name: &str, rows: &[BTreeMap<String, String>], images: Option<&Path>, pattern: Option<&str>, dir: &Path, label: &str) -> ExportJob {
    let settings = crate::state::read(&state.settings).clone();
    let rows = crate::services::cutout::prepare_rows(&state.paths, &settings, rows, images);
    let project = build_project(template, name, &rows, images);
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    // Without a name of their own, videos are numbered video-001, video-002, … counting the ones still being made.
    let output = match pattern.filter(|n| !n.trim().is_empty()) {
        Some(pattern) => naming::output_path(dir, pattern, name, None, &date),
        None => {
            let queued: Vec<PathBuf> = state.queue.list().iter().map(|j| PathBuf::from(&j.output_path)).collect();
            naming::next_numbered(dir, "video", "mp4", &queued)
        }
    };
    let scenes: Vec<usize> = (0..project.scenes.len()).collect();
    state.queue.enqueue(Arc::new(project), state.paths.projects.clone(), scenes, output, label.to_owned())
}

#[tauri::command]
pub fn list_export_jobs(state: Shared) -> Vec<ExportJob> {
    state.queue.list()
}

#[tauri::command]
pub fn cancel_export_job(state: Shared, id: String) {
    state.queue.cancel(&id);
}

#[tauri::command]
pub fn clear_finished_jobs(state: Shared) {
    state.queue.clear_finished();
}
