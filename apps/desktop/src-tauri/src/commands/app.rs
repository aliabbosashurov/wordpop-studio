use std::path::PathBuf;

use serde::Serialize;
use tauri::State;
use ts_rs::TS;
use wordpop_media::FfmpegTools;

use super::Shared;
use crate::error::{CommandError, CommandResult};
use crate::paths::AppPaths;
use crate::services::library::open_in_finder;
use crate::settings::AppSettings;
use crate::state::{library_root, read, write};

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppInfo {
    pub version: String,
    pub paths: AppPaths,
    #[ts(type = "string")]
    pub library_dir: PathBuf,
    #[ts(type = "string")]
    pub export_dir: PathBuf,
    pub ffmpeg: Option<FfmpegTools>,
}

fn info(state: &Shared) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        paths: state.paths.clone(),
        library_dir: state.library_dir(),
        export_dir: state.export_dir(),
        ffmpeg: read(&state.tools).clone(),
    }
}

#[tauri::command]
pub fn get_app_info(state: Shared) -> AppInfo {
    info(&state)
}

#[tauri::command]
pub fn get_settings(state: Shared) -> AppSettings {
    read(&state.settings).clone()
}

/// Validates and stores settings. Changing the library location or the
/// FFmpeg path takes effect immediately.
#[tauri::command]
pub fn set_settings(app: tauri::AppHandle, state: Shared, settings: AppSettings) -> CommandResult<AppInfo> {
    let settings = settings.sanitized();
    for (label, dir) in [("Asset library", &settings.asset_library_dir), ("Export folder", &settings.export_dir)] {
        if let Some(d) = dir {
            std::fs::create_dir_all(d).map_err(|e| CommandError(format!("{label} “{d}” is not usable: {e}")))?;
        }
    }
    let library_changed = library_root(&state.paths, &settings) != state.library_dir();
    settings.save(&state.paths.settings_file())?;
    *write(&state.settings) = settings;
    state.refresh_tools();
    if library_changed {
        let _ = tauri::Manager::asset_protocol_scope(&app).allow_directory(state.library_dir(), true);
        state.rescan();
        state.watch_library(&app);
    }
    Ok(info(&state))
}

/// Opens (or reveals) a folder/file inside the app's known locations.
#[tauri::command]
pub fn open_path(state: Shared, path: String, reveal: bool) -> CommandResult<()> {
    let path = PathBuf::from(path);
    let allowed = [state.paths.support.clone(), state.library_dir(), state.export_dir()];
    let canonical = path.canonicalize().map_err(|e| CommandError(format!("{}: {e}", path.display())))?;
    // Videos exported to a folder of the user's choosing can be revealed too.
    let exported = state.queue.list().iter().any(|j| PathBuf::from(&j.output_path).canonicalize().is_ok_and(|o| o == canonical));
    if !exported && !allowed.iter().filter_map(|a| a.canonicalize().ok()).any(|a| canonical.starts_with(a)) {
        return Err("That location is outside the WordPop Studio folders".into());
    }
    open_in_finder(&canonical, reveal)?;
    Ok(())
}

#[tauri::command]
pub fn open_library_folder(state: Shared) -> CommandResult<()> {
    let dir = state.library_dir();
    std::fs::create_dir_all(&dir)?;
    open_in_finder(&dir, false)?;
    Ok(())
}

/// Lets the frontend ignore the unused-state warning in tests.
#[allow(dead_code)]
fn _assert_state(_: State<'_, std::sync::Arc<crate::state::AppState>>) {}
