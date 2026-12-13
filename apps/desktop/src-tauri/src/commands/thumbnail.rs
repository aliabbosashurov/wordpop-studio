//! Thumbnails: the cover image of a video, drawn from the template's thumbnail design.
//!
//! The preview, the template gallery and the saved file all come from [`wordpop_compose::build_thumbnail`],
//! so the picture the user approves is the picture that is saved.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;
use tauri::ipc::Response;
use ts_rs::TS;
use wordpop_core::Template;
use wordpop_rendering::naming;

use super::Shared;
use crate::error::CommandResult;
use crate::state::AppState;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailRequest {
    pub template: Template,
    /// Every question of the video.
    pub rows: Vec<BTreeMap<String, String>>,
    /// Which questions' photos fill the thumbnail's photo slots, in order.
    pub picks: Vec<u32>,
    /// The headline, as typed.
    pub title: String,
    /// Positions (counting from 0) of the title's words that stand out.
    pub highlight: Vec<u32>,
    /// Reels / Shorts shape (1080×1920) instead of the long-video one (1920×1080).
    pub vertical: bool,
    /// Apply the changes made to the video's font and colours (see `thumbnail_follows`).
    pub follow: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailPreviewRequest {
    pub thumbnail: ThumbnailRequest,
    /// Output scale relative to the full size.
    pub scale: f32,
    /// Hatch empty photo slots (the editor does; the template gallery does not).
    pub placeholders: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailExportRequest {
    pub thumbnail: ThumbnailRequest,
    pub file_name: Option<String>,
    pub output_dir: Option<String>,
}

/// The questions' rows for the photo slots, with background removal applied (cached after the first time).
fn photo_rows(state: &AppState, request: &ThumbnailRequest) -> Vec<BTreeMap<String, String>> {
    let picked: Vec<_> = request.picks.iter().filter_map(|&i| request.rows.get(i as usize).cloned()).collect();
    let settings = crate::state::read(&state.settings).clone();
    crate::services::cutout::prepare_rows(&state.paths, &settings, &picked, None)
}

fn build(request: &ThumbnailRequest, frames: &[BTreeMap<String, String>], fonts: &mut wordpop_graphics::FontLibrary) -> CommandResult<wordpop_compose::ThumbnailRender> {
    wordpop_compose::build_thumbnail(&request.template, frames, &request.title, &request.highlight, request.vertical, request.follow, fonts)
        .ok_or_else(|| format!("“{}” has no thumbnail design yet.", request.template.name).into())
}

/// Renders the thumbnail. Response layout as in `render_preview`: `width: u32 LE`, `height: u32 LE`, RGBA bytes.
#[tauri::command]
pub async fn render_thumbnail(state: Shared<'_>, request: ThumbnailPreviewRequest) -> CommandResult<Response> {
    let state = Arc::clone(&state);
    let bytes = tauri::async_runtime::spawn_blocking(move || -> CommandResult<Vec<u8>> {
        let frames = photo_rows(&state, &request.thumbnail);
        let mut renderer = state.renderer();
        let thumb = build(&request.thumbnail, &frames, renderer.fonts_mut())?;
        let frame = wordpop_compose::render_thumbnail(&mut renderer, &thumb, request.scale.clamp(0.1, 1.0), request.placeholders)?;
        Ok(super::pack_frame(&frame))
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Response::new(bytes))
}

/// Saves the thumbnail as a full-size JPEG (under YouTube's 2 MB limit) and returns its path.
/// An existing file is never overwritten; a number is added instead.
#[tauri::command]
pub async fn export_thumbnail(state: Shared<'_>, request: ThumbnailExportRequest) -> CommandResult<String> {
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || -> CommandResult<String> {
        let frames = photo_rows(&state, &request.thumbnail);
        let frame = {
            let mut renderer = state.renderer();
            let thumb = build(&request.thumbnail, &frames, renderer.fonts_mut())?;
            wordpop_compose::render_thumbnail(&mut renderer, &thumb, 1.0, false)?
        };
        let jpeg = wordpop_compose::thumbnail_jpeg(&frame)?;
        let dir = super::ensure_dir(state.output_dir(request.output_dir.as_deref()))?;
        // Without a name of their own, thumbnails are numbered thumbnail-001, thumbnail-002, …
        let path = match request.file_name.filter(|n| !n.trim().is_empty()) {
            Some(pattern) => {
                let project = request.thumbnail.template.name.clone();
                naming::output_path_ext(&dir, &pattern, &project, None, &chrono::Local::now().format("%Y-%m-%d").to_string(), "jpg")
            }
            None => naming::next_numbered(&dir, "thumbnail", "jpg", &[]),
        };
        std::fs::write(&path, jpeg)?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The request the interface sends, with the shipped Comic Pop file as the template.
    #[test]
    fn reads_the_request_the_interface_sends() {
        let template = include_str!("../../../../../assets/templates/comic-pop.json");
        let json = format!(r#"{{"thumbnail":{{"template":{template},"rows":[{{"image":"/a.png"}}],"picks":[0],"title":"Only 1% can beat this quiz!","highlight":[1],"vertical":true,"follow":true}},"scale":0.5,"placeholders":true}}"#);
        let request: ThumbnailPreviewRequest = serde_json::from_str(&json).unwrap();
        assert!(request.thumbnail.vertical && request.placeholders);
        let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets");
        let mut fonts = wordpop_compose::fonts::load_fonts(&assets, &std::env::temp_dir());
        let thumb = wordpop_compose::build_thumbnail(&request.thumbnail.template, &request.thumbnail.rows, &request.thumbnail.title, &request.thumbnail.highlight, true, true, &mut fonts).unwrap();
        assert_eq!((thumb.canvas.width, thumb.canvas.height), (1080, 1920));
        let export: ThumbnailExportRequest = serde_json::from_str(&format!(r#"{{"thumbnail":{{"template":{template},"rows":[],"picks":[],"title":"","highlight":[],"vertical":false,"follow":false}},"fileName":null}}"#)).unwrap();
        assert!(export.output_dir.is_none());
    }
}
