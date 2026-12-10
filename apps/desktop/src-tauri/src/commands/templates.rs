use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use wordpop_core::{AssetRef, AssetScope, ComponentDef, Element, ElementKind, Project, Template};
use wordpop_project::batch::CsvImport;
use wordpop_project::template_from_project;

use super::Shared;
use crate::error::CommandResult;

#[tauri::command]
pub fn list_templates(state: Shared) -> Vec<Template> {
    state.template_store().list()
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

/// Saves the current project's scenes as a new user template.
#[tauri::command]
pub fn create_template_from_project(state: Shared, project: Project, name: String) -> CommandResult<Template> {
    let base = project.template_id.as_deref().and_then(|id| state.template_store().get(id).ok());
    let template = template_from_project(&project, name.trim(), base.as_ref());
    Ok(state.template_store().save(&template)?)
}

#[tauri::command]
pub fn list_components(state: Shared) -> Vec<ComponentDef> {
    state.component_store().list()
}

#[tauri::command]
pub fn save_component(state: Shared, name: String, elements: Vec<Element>) -> CommandResult<ComponentDef> {
    Ok(state.component_store().save(&name, elements)?)
}

#[tauri::command]
pub fn delete_component(state: Shared, id: String) -> CommandResult<()> {
    Ok(state.component_store().delete(&id)?)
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
