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
pub fn export_video(state: Shared, template: Template, rows: Vec<BTreeMap<String, String>>, file_name: Option<String>) -> CommandResult<ExportJob> {
    if rows.is_empty() {
        return Err("Add at least one question first".into());
    }
    let first = rows[0].get("word").filter(|w| !w.trim().is_empty()).cloned().unwrap_or_else(|| template.name.clone());
    let name = if rows.len() > 1 { format!("{first} +{}", rows.len() - 1) } else { first };
    Ok(enqueue(&state, &template, &name, &rows, None, file_name.as_deref(), "Video"))
}

/// Queues one video per row (CSV batch). Rows are processed one after another.
#[tauri::command]
pub fn export_batch(state: Shared, template: Template, rows: Vec<BTreeMap<String, String>>, images_dir: Option<String>) -> CommandResult<Vec<ExportJob>> {
    if rows.is_empty() {
        return Err("There are no entries to export".into());
    }
    let dir = images_dir.map(PathBuf::from);
    let total = rows.len();
    Ok(rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let name = row.get("word").filter(|w| !w.trim().is_empty()).cloned().unwrap_or_else(|| format!("{}-{}", template.name, i + 1));
            enqueue(&state, &template, &name, std::slice::from_ref(row), dir.as_deref(), None, &format!("{} of {total}", i + 1))
        })
        .collect())
}

fn enqueue(state: &AppState, template: &Template, name: &str, rows: &[BTreeMap<String, String>], images: Option<&Path>, pattern: Option<&str>, label: &str) -> ExportJob {
    let settings = crate::state::read(&state.settings).clone();
    let rows = crate::services::cutout::prepare_rows(&state.paths, &settings, rows, images);
    let project = build_project(template, name, &rows, images);
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let pattern = pattern.filter(|n| !n.trim().is_empty()).unwrap_or("{project}");
    let output = naming::output_path(&state.export_dir(), pattern, name, None, &date);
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
