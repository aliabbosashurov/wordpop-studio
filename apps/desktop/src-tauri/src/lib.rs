//! WordPop Studio desktop shell (Tauri 2).

mod commands;
mod error;
mod paths;
mod services;
mod settings;
mod state;

use std::path::PathBuf;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{Emitter, Manager};

use crate::paths::AppPaths;
use crate::state::AppState;

/// Bundled assets: the app resources when packaged, the repository `assets/`
/// folder during development.
fn builtin_assets(app: &tauri::AppHandle) -> PathBuf {
    let bundled = app.path().resource_dir().ok().map(|d| d.join("assets"));
    match bundled {
        Some(dir) if dir.join("fonts").is_dir() => dir,
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets").components().collect(),
    }
}

/// The macOS menu bar. Custom commands emit `menu-action` to the web view;
/// everything else is a standard system item, so the usual shortcuts work.
fn build_menu(app: &tauri::AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, text: &str, accel: Option<&str>| MenuItem::with_id(app, id, text, true, accel);
    let sep = || PredefinedMenuItem::separator(app);

    let app_menu = Submenu::with_items(
        app,
        "WordPop Studio",
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &sep()?,
            &item("settings", "Settings…", Some("CmdOrCtrl+,"))?,
            &sep()?,
            &PredefinedMenuItem::services(app, None)?,
            &sep()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &sep()?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &item("from-json", "Create Videos from JSON…", Some("CmdOrCtrl+J"))?,
            &item("batch", "Batch from CSV…", Some("CmdOrCtrl+Shift+B"))?,
            &sep()?,
            &item("save-template", "Save as Template…", Some("CmdOrCtrl+S"))?,
            &item("export", "Export Video", Some("CmdOrCtrl+E"))?,
            &item("thumbnail", "Create Thumbnail…", Some("CmdOrCtrl+T"))?,
            &sep()?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &item("undo", "Undo", Some("CmdOrCtrl+Z"))?,
            &item("redo", "Redo", Some("CmdOrCtrl+Shift+Z"))?,
            &sep()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &item("view-question", "Show Question", Some("CmdOrCtrl+1"))?,
            &item("view-answer", "Show Answer", Some("CmdOrCtrl+2"))?,
            &item("play", "Play or Pause (Space)", None)?,
            &sep()?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;
    let window = Submenu::with_items(app, "Window", true, &[&PredefinedMenuItem::minimize(app, None)?, &PredefinedMenuItem::maximize(app, None)?])?;
    Menu::with_items(app, &[&app_menu, &file, &edit, &view, &window])
}

pub fn run() {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).init();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            app.set_menu(build_menu(&handle)?)?;
            app.on_menu_event(|app, event| {
                let _ = app.emit("menu-action", event.id().as_ref());
            });
            let support = handle.path().data_dir()?;
            let paths = AppPaths::new(&support, builtin_assets(&handle));
            paths.ensure()?;
            paths.clear_session_cache();
            let state = AppState::new(paths, &handle);
            let scope = handle.asset_protocol_scope();
            let _ = scope.allow_directory(&state.paths.builtin_assets, true);
            let _ = scope.allow_directory(state.library_dir(), true);
            let _ = scope.allow_directory(&state.paths.cache, true);
            state.rescan();
            state.watch_library(&handle);
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::app::get_settings,
            commands::app::set_settings,
            commands::app::open_path,
            commands::app::open_library_folder,
            commands::assets::list_assets,
            commands::assets::files_exist,
            commands::assets::rescan_assets,
            commands::assets::import_assets,
            commands::assets::list_font_families,
            commands::preview::render_preview,
            commands::preview::prepare_preview,
            commands::preview::render_timeline_frame,
            commands::preview::render_template_frame,
            commands::preview::render_preview_audio,
            commands::preview::allow_asset_file,
            commands::templates::list_templates,
            commands::templates::remove_background,
            commands::templates::fit_templates,
            commands::templates::save_template,
            commands::templates::duplicate_template,
            commands::templates::rename_template,
            commands::templates::delete_template,
            commands::templates::import_template,
            commands::templates::export_template,
            commands::templates::parse_csv_file,
            commands::templates::match_row_images,
            commands::checks::check_export,
            commands::checks::check_thumbnail_request,
            commands::checks::thumbnail_follows,
            commands::thumbnail::render_thumbnail,
            commands::thumbnail::export_thumbnail,
            commands::export::export_video,
            commands::export::export_batch,
            commands::export::list_export_jobs,
            commands::export::cancel_export_job,
            commands::export::clear_finished_jobs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WordPop Studio");
}
