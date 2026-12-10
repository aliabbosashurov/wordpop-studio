use std::path::PathBuf;

use wordpop_assets::{AssetEntry, AssetKind, ScanSummary};

use super::Shared;
use crate::error::CommandResult;
use crate::services::library::import_files;
use crate::state::read;

/// All indexed assets (built-in and user), in stable order.
#[tauri::command]
pub fn list_assets(state: Shared) -> Vec<AssetEntry> {
    read(&state.library).all()
}

/// Forces a rescan (the watcher normally does this automatically).
#[tauri::command]
pub async fn rescan_assets(state: Shared<'_>) -> CommandResult<ScanSummary> {
    let state = std::sync::Arc::clone(&state);
    Ok(tauri::async_runtime::spawn_blocking(move || state.rescan()).await.map_err(|e| e.to_string())?)
}

/// Copies files into the library (used by "Add…" buttons and drag and drop),
/// then rescans.
#[tauri::command]
pub async fn import_assets(state: Shared<'_>, kind: AssetKind, category: String, files: Vec<String>) -> CommandResult<u32> {
    let state = std::sync::Arc::clone(&state);
    let count = tauri::async_runtime::spawn_blocking(move || -> CommandResult<u32> {
        let files: Vec<PathBuf> = files.into_iter().map(PathBuf::from).collect();
        let copied = import_files(&state.library_dir(), kind, &category, &files)?;
        state.rescan();
        Ok(u32::try_from(copied.len()).unwrap_or(u32::MAX))
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(count)
}

/// Font family names available to the renderer.
#[tauri::command]
pub fn list_font_families(state: Shared) -> Vec<String> {
    state.preview.lock().unwrap_or_else(std::sync::PoisonError::into_inner).fonts_mut().families()
}

/// For each path, whether it is an existing file (used to validate pasted JSON).
#[tauri::command]
pub fn files_exist(paths: Vec<String>) -> Vec<bool> {
    paths.iter().map(|p| PathBuf::from(p).is_file()).collect()
}
