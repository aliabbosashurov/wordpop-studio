use std::path::PathBuf;
use std::sync::Arc;

use serde::Deserialize;
use tauri::ipc::Response;
use ts_rs::TS;
use wordpop_animation::EvalMode;
use wordpop_core::{AssetRoots, Canvas, Scene};
use wordpop_graphics::{RenderOptions, Renderer};

use super::Shared;
use crate::error::CommandResult;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreviewRequest {
    /// Project bundle directory (resolves `project`-scoped assets).
    pub project_dir: Option<String>,
    pub canvas: Canvas,
    pub scene: Scene,
    /// Scene before `scene`, needed to draw an active transition.
    pub previous: Option<Scene>,
    pub time_ms: f64,
    /// Output scale relative to the canvas.
    pub scale: f32,
    /// Show elements in their resting state (editing) instead of animating.
    pub settled: bool,
}

/// Renders one preview frame.
///
/// Response layout: `width: u32 LE`, `height: u32 LE`, then `width*height*4`
/// RGBA bytes. Raw pixels avoid PNG encode/decode latency during playback.
#[tauri::command]
pub async fn render_preview(state: Shared<'_>, request: PreviewRequest) -> CommandResult<Response> {
    let state = Arc::clone(&state);
    let bytes = tauri::async_runtime::spawn_blocking(move || -> CommandResult<Vec<u8>> {
        let resolver = Arc::new(AssetRoots {
            builtin: Some(state.paths.builtin_assets.clone()),
            library: Some(state.library_dir()),
            project: request.project_dir.map(PathBuf::from),
        });
        let mut renderer = state.preview.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        renderer.set_resolver(resolver);
        let mode = if request.settled { EvalMode::Settled } else { EvalMode::Timeline };
        let opts = RenderOptions::preview(request.scale.clamp(0.1, 1.0), mode);
        let frame = render(&mut renderer, &request.canvas, request.previous.as_ref(), &request.scene, request.time_ms, opts)?;
        let mut out = Vec::with_capacity(8 + frame.rgba().len());
        out.extend_from_slice(&frame.width().to_le_bytes());
        out.extend_from_slice(&frame.height().to_le_bytes());
        out.extend_from_slice(frame.rgba());
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Response::new(bytes))
}

fn render(
    r: &mut Renderer,
    canvas: &Canvas,
    previous: Option<&Scene>,
    scene: &Scene,
    time_ms: f64,
    opts: RenderOptions,
) -> CommandResult<wordpop_graphics::Frame> {
    Ok(r.render_frame(canvas, previous, scene, time_ms.max(0.0), opts)?)
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimelinePreviewRequest {
    /// Position on the whole-video timeline.
    pub time_ms: f64,
    pub scale: f32,
    /// Cheaper resampling while the video is playing; paused frames use export quality.
    #[serde(default)]
    pub fast: bool,
}

/// Builds the video shown in the preview (instantiation and background removal) once, so frames
/// only have to send a time. Call it whenever the design or the questions change.
#[tauri::command]
pub async fn prepare_preview(
    state: Shared<'_>,
    template: wordpop_core::Template,
    rows: Vec<std::collections::BTreeMap<String, String>>,
) -> CommandResult<()> {
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::state::read(&state.settings).clone();
        let rows = crate::services::cutout::prepare_rows(&state.paths, &settings, &rows, None);
        let project = super::templates::build_project(&template, "Preview", &rows, None);
        let timeline = wordpop_core::Timeline::build(&project.scenes, project.canvas.fps);
        *state.preview_video.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::new(crate::state::PreviewVideo { project, timeline }));
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Renders the frame of the *whole video* at `time_ms` from the prepared preview.
#[tauri::command]
pub async fn render_timeline_frame(state: Shared<'_>, request: TimelinePreviewRequest) -> CommandResult<Response> {
    let state = Arc::clone(&state);
    let bytes = tauri::async_runtime::spawn_blocking(move || -> CommandResult<Vec<u8>> {
        let video = state.preview_video.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone().ok_or("The preview is not ready yet")?;
        video_frame(&state, &video, &request)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Response::new(bytes))
}

/// One-off frame of a design (template gallery thumbnails); does not touch the prepared preview.
#[tauri::command]
pub async fn render_template_frame(
    state: Shared<'_>,
    template: wordpop_core::Template,
    rows: Vec<std::collections::BTreeMap<String, String>>,
    request: TimelinePreviewRequest,
) -> CommandResult<Response> {
    let state = Arc::clone(&state);
    let bytes = tauri::async_runtime::spawn_blocking(move || -> CommandResult<Vec<u8>> {
        let project = super::templates::build_project(&template, "Preview", &rows, None);
        let timeline = wordpop_core::Timeline::build(&project.scenes, project.canvas.fps);
        video_frame(&state, &crate::state::PreviewVideo { project, timeline }, &request)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Response::new(bytes))
}

/// Same timeline lookup and renderer as export. Response layout as in [`render_preview`].
fn video_frame(state: &crate::state::AppState, video: &crate::state::PreviewVideo, request: &TimelinePreviewRequest) -> CommandResult<Vec<u8>> {
    let (project, timeline) = (&video.project, &video.timeline);
    let resolver = Arc::new(AssetRoots { builtin: Some(state.paths.builtin_assets.clone()), library: Some(state.library_dir()), project: None });
    let last = timeline.total_frames.saturating_sub(1);
    let frame_no = (request.time_ms.max(0.0) / project.canvas.fps.frame_to_ms(1)).floor().min(f64::from(last)) as u32;
    let span = timeline.locate(frame_no).ok_or("frame outside timeline")?;
    let idx = span.scene_index as usize;
    let scene_ms = timeline.fps.frame_to_ms(frame_no - span.start_frame);
    let previous = idx.checked_sub(1).map(|i| &project.scenes[i]);
    let mut renderer = state.preview.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    renderer.set_resolver(resolver);
    let mut opts = RenderOptions::preview(request.scale.clamp(0.1, 1.0), EvalMode::Timeline);
    if !request.fast {
        opts.quality = wordpop_graphics::Quality::Final;
    }
    let frame = render(&mut renderer, &project.canvas, previous, &project.scenes[idx], scene_ms, opts)?;
    let mut out = Vec::with_capacity(8 + frame.rgba().len());
    out.extend_from_slice(&frame.width().to_le_bytes());
    out.extend_from_slice(&frame.height().to_le_bytes());
    out.extend_from_slice(frame.rgba());
    Ok(out)
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AudioPreviewRequest {
    pub template: wordpop_core::Template,
    pub rows: Vec<std::collections::BTreeMap<String, String>>,
}

/// Mixes the video's soundtrack with the export mixer and returns the WAV path
/// (cached by content), so the preview plays exactly what the export contains.
/// Returns `None` when the video has no sound at all.
#[tauri::command]
pub async fn render_preview_audio(state: Shared<'_>, request: AudioPreviewRequest) -> CommandResult<Option<String>> {
    use std::hash::{Hash, Hasher};
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || -> CommandResult<Option<String>> {
        let settings = crate::state::read(&state.settings).clone();
        let rows = crate::services::cutout::prepare_rows(&state.paths, &settings, &request.rows, None);
        let project = super::templates::build_project(&request.template, "Preview", &rows, None);
        let tools = crate::state::read(&state.tools).clone().ok_or("FFmpeg was not found, so the sound preview is unavailable.")?;
        let resolver = AssetRoots { builtin: Some(state.paths.builtin_assets.clone()), library: Some(state.library_dir()), project: None };
        let timeline = wordpop_core::Timeline::build(&project.scenes, project.canvas.fps);
        let scene_refs: Vec<&Scene> = project.scenes.iter().collect();
        let mut probe = wordpop_rendering::audio_plan::ProbeCache::new(tools.ffprobe.clone());
        let clips = wordpop_rendering::audio_plan::plan_audio(&scene_refs, &timeline, &project.music, &resolver, &mut probe);
        if clips.is_empty() {
            return Ok(None);
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        format!("{clips:?}{}", timeline.total_frames).hash(&mut hasher);
        let dir = state.paths.cache.join("preview-audio");
        std::fs::create_dir_all(&dir)?;
        let out = dir.join(format!("{:016x}.wav", hasher.finish()));
        if !out.is_file() {
            wordpop_media::render_mix(&tools.ffmpeg, &clips, timeline.duration_ms(), &out)?;
            // Keep the cache small: drop older mixes.
            if let Ok(entries) = std::fs::read_dir(&dir) {
                let mut files: Vec<_> = entries.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
                files.sort();
                for (_, old) in files.iter().rev().skip(8) {
                    let _ = std::fs::remove_file(old);
                }
            }
        }
        Ok(Some(out.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Lets the preview play a file the user picked outside the library.
#[tauri::command]
pub fn allow_asset_file(app: tauri::AppHandle, path: String) -> CommandResult<()> {
    use tauri::Manager;
    app.asset_protocol_scope().allow_file(path).map_err(|e| e.to_string())?;
    Ok(())
}
