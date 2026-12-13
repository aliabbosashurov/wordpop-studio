//! Shared application state.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, RwLock};

use tauri::{AppHandle, Emitter};
use wordpop_assets::LibraryWatcher;
use wordpop_core::AssetRoots;
use wordpop_graphics::Renderer;
use wordpop_media::FfmpegTools;
use wordpop_project::TemplateStore;
use wordpop_rendering::queue::{ContextProvider, JobListener};
use wordpop_rendering::{ExportContext, RenderQueue, RendererFactory};

use crate::paths::AppPaths;
use crate::services::fonts::load_fonts;
use crate::services::library::{self, LibrarySnapshot};
use crate::settings::AppSettings;

pub const EVENT_LIBRARY_CHANGED: &str = "library-changed";
pub const EVENT_EXPORT_JOB: &str = "export-job";

/// A built project and its timeline, ready for frame lookups.
pub struct PreviewVideo {
    pub project: wordpop_core::Project,
    pub timeline: wordpop_core::Timeline,
}

/// Everything commands need. Cheap to clone via `Arc`.
pub struct AppState {
    pub paths: AppPaths,
    pub settings: Arc<RwLock<AppSettings>>,
    pub tools: Arc<RwLock<Option<FfmpegTools>>>,
    pub library: RwLock<LibrarySnapshot>,
    pub preview: Mutex<Renderer>,
    /// The video currently shown in the preview, built once per edit instead of once per frame.
    pub preview_video: Mutex<Option<Arc<PreviewVideo>>>,
    pub queue: RenderQueue,
    watcher: Mutex<Option<LibraryWatcher>>,
}

pub fn read<T>(lock: &RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn write<T>(lock: &RwLock<T>) -> std::sync::RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// User library root implied by `settings`.
#[must_use]
pub fn library_root(paths: &AppPaths, settings: &AppSettings) -> PathBuf {
    settings.asset_library_dir.as_ref().map_or_else(|| paths.default_library.clone(), PathBuf::from)
}

fn ffmpeg_hint(settings: &AppSettings) -> Option<PathBuf> {
    settings.ffmpeg_path.as_ref().map(PathBuf::from)
}

impl AppState {
    pub fn new(paths: AppPaths, app: &AppHandle) -> Arc<Self> {
        let settings = AppSettings::load(&paths.settings_file());
        let library_dir = library_root(&paths, &settings);
        let tools = wordpop_media::locate_tools(ffmpeg_hint(&settings).as_deref())
            .inspect_err(|e| tracing::warn!(%e, "FFmpeg not available"))
            .ok();

        let settings = Arc::new(RwLock::new(settings));
        let tools = Arc::new(RwLock::new(tools));
        let renderer = Renderer::new(load_fonts(&paths.builtin_assets, &library_dir), Arc::new(AssetRoots::default()));

        let provider: ContextProvider = {
            let (paths, settings, tools) = (paths.clone(), Arc::clone(&settings), Arc::clone(&tools));
            Arc::new(move |project_dir, job_id| {
                let tools = read(&tools).clone().ok_or_else(|| {
                    "FFmpeg was not found. Install it (brew install ffmpeg) or set its location in Settings.".to_owned()
                })?;
                let s = read(&settings).clone();
                let library = library_root(&paths, &s);
                let resolver = Arc::new(AssetRoots {
                    builtin: Some(paths.builtin_assets.clone()),
                    library: Some(library.clone()),
                    project: Some(project_dir.to_path_buf()),
                });
                let (builtin, r2) = (paths.builtin_assets.clone(), Arc::clone(&resolver));
                let factory: RendererFactory = Arc::new(move || Renderer::new(load_fonts(&builtin, &library), r2.clone()));
                let threads = if s.export_threads == 0 { wordpop_rendering::export::default_threads() } else { s.export_threads as usize };
                Ok(ExportContext { tools, resolver, renderer_factory: factory, work_dir: paths.render_scratch().join(job_id), threads, verify: s.verify_exports })
            })
        };
        let handle = app.clone();
        let listener: JobListener = Arc::new(move |job| {
            let _ = handle.emit(EVENT_EXPORT_JOB, job);
        });
        let queue = RenderQueue::start(provider, listener);

        Arc::new(Self {
            paths,
            settings,
            tools,
            library: RwLock::new(LibrarySnapshot::default()),
            preview: Mutex::new(renderer),
            preview_video: Mutex::new(None),
            queue,
            watcher: Mutex::new(None),
        })
    }

    #[must_use]
    pub fn library_dir(&self) -> PathBuf {
        library_root(&self.paths, &read(&self.settings))
    }

    #[must_use]
    pub fn export_dir(&self) -> PathBuf {
        read(&self.settings).export_dir.as_ref().map_or_else(|| self.paths.default_exports.clone(), PathBuf::from)
    }

    #[must_use]
    pub fn template_store(&self) -> TemplateStore {
        TemplateStore::new(self.library_dir().join("Templates"))
    }

    /// Where built-in assets and the user's library are found (and, for a project being previewed, its own folder).
    pub fn asset_roots(&self, project: Option<PathBuf>) -> Arc<AssetRoots> {
        Arc::new(AssetRoots { builtin: Some(self.paths.builtin_assets.clone()), library: Some(self.library_dir()), project })
    }

    /// The shared renderer of previews and thumbnails, set up to find the app's assets.
    pub fn renderer(&self) -> MutexGuard<'_, Renderer> {
        let mut renderer = self.lock_renderer();
        renderer.set_resolver(self.asset_roots(None));
        renderer
    }

    /// The shared renderer as it is (fonts and caches only).
    pub fn lock_renderer(&self) -> MutexGuard<'_, Renderer> {
        self.preview.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The folder a video or thumbnail goes to: the one asked for, else the export folder from Settings.
    pub fn output_dir(&self, requested: Option<&str>) -> PathBuf {
        requested.map(str::trim).filter(|d| !d.is_empty()).map_or_else(|| self.export_dir(), PathBuf::from)
    }

    /// Rescans libraries and reloads preview fonts.
    pub fn rescan(&self) -> wordpop_assets::ScanSummary {
        let root = self.library_dir();
        let ffprobe = read(&self.tools).as_ref().map(|t| t.ffprobe.clone());
        let summary = library::scan_all(&self.paths, &root, ffprobe.as_deref(), &mut write(&self.library));
        let fonts = load_fonts(&self.paths.builtin_assets, &root);
        *self.lock_renderer() = Renderer::new(fonts, Arc::new(AssetRoots::default()));
        summary
    }

    /// (Re)starts watching the user library; changes trigger a rescan.
    pub fn watch_library(self: &Arc<Self>, app: &AppHandle) {
        let (state, handle) = (Arc::clone(self), app.clone());
        let started = LibraryWatcher::start(&[self.library_dir()], move || {
            let summary = state.rescan();
            let _ = handle.emit(EVENT_LIBRARY_CHANGED, summary);
        });
        match started {
            Ok(w) => *self.watcher.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(w),
            Err(err) => tracing::warn!(%err, "library watcher unavailable"),
        }
    }

    /// Re-detects FFmpeg after the user changed its path.
    pub fn refresh_tools(&self) {
        let hint = ffmpeg_hint(&read(&self.settings));
        *write(&self.tools) = wordpop_media::locate_tools(hint.as_deref()).ok();
    }
}
