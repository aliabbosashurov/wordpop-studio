use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use wordpop_core::Template;
use wordpop_project::batch::CsvImport;

use super::Shared;
use crate::error::CommandResult;

#[tauri::command]
pub fn list_templates(state: Shared) -> Vec<Template> {
    state.template_store().list()
}

/// Lays templates out again for a canvas (for example 1920×1080 from the 1080×1920 built-ins) so one
/// design serves every format. Positions, sizes and pixel quantities are recomputed; the look is kept.
#[tauri::command]
pub fn fit_templates(templates: Vec<Template>, width: u32, height: u32) -> CommandResult<Vec<Template>> {
    if width == 0 || height == 0 || !width.is_multiple_of(2) || !height.is_multiple_of(2) {
        return Err("The video size must be even numbers greater than zero.".to_owned().into());
    }
    Ok(templates
        .iter()
        .map(|t| wordpop_project::reflow::fit_to_canvas(t, wordpop_core::Canvas { width, height, fps: t.canvas.fps }))
        .collect())
}

#[tauri::command]
pub fn save_template(state: Shared, template: Template) -> CommandResult<Template> {
    Ok(state.template_store().save(&template)?)
}

#[tauri::command]
pub fn duplicate_template(state: Shared, id: String, name: Option<String>) -> CommandResult<Template> {
    Ok(state.template_store().duplicate(&id, name.as_deref())?)
}

#[tauri::command]
pub fn rename_template(state: Shared, id: String, name: String) -> CommandResult<Template> {
    Ok(state.template_store().rename(&id, &name)?)
}

#[tauri::command]
pub fn delete_template(state: Shared, id: String) -> CommandResult<()> {
    Ok(state.template_store().delete(&id)?)
}

#[tauri::command]
pub fn import_template(state: Shared, path: String) -> CommandResult<Template> {
    Ok(state.template_store().import(&PathBuf::from(path))?)
}

#[tauri::command]
pub fn export_template(state: Shared, id: String, path: String) -> CommandResult<()> {
    Ok(state.template_store().export(&id, &PathBuf::from(path))?)
}

pub use wordpop_compose::build_project;

/// Parses a CSV file of vocabulary entries (columns: word, pronunciation,
/// definition, image).
#[tauri::command]
pub fn parse_csv_file(path: String) -> CommandResult<CsvImport> {
    let text = std::fs::read_to_string(&path)?;
    Ok(wordpop_project::batch::parse_csv(&text)?)
}

/// Matches each row's `image` value against the files of a folder.
#[tauri::command]
pub fn match_row_images(rows: Vec<BTreeMap<String, String>>, folder: String) -> CommandResult<Vec<wordpop_project::batch::ImageMatch>> {
    let files: Vec<PathBuf> = std::fs::read_dir(&folder)?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    Ok(wordpop_project::batch::match_images(&rows, &files))
}

/// Removes the background of a photo now (so the UI can show progress and
/// errors); the result is cached and reused by preview and export.
#[tauri::command]
pub async fn remove_background(state: Shared<'_>, path: String) -> CommandResult<String> {
    let state = std::sync::Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::state::read(&state.settings).clone();
        crate::services::cutout::cut_out(&state.paths, &settings, Path::new(&path)).map(|p| p.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(Into::into)
}
