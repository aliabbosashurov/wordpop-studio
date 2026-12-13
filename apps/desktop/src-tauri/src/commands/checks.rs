//! Checks before exporting: problems the user can still fix, shown beside the Export button.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use ts_rs::TS;
use wordpop_compose::{Level, check_thumbnail, check_video, guides};
use wordpop_core::Template;

use super::Shared;
use super::thumbnail::ThumbnailRequest;
use crate::error::CommandResult;

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CheckLevel {
    /// The export cannot give a good result; the interface stops it.
    Error,
    /// It will work, but the result may disappoint.
    Warning,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CheckIssue {
    pub level: CheckLevel,
    pub message: String,
    /// About the whole setup (FFmpeg, the save folder), not one video: shown once however many videos are checked.
    pub general: bool,
}

impl From<wordpop_compose::Issue> for CheckIssue {
    fn from(i: wordpop_compose::Issue) -> Self {
        Self { level: if i.level == Level::Error { CheckLevel::Error } else { CheckLevel::Warning }, message: i.message, general: false }
    }
}

/// An area of the thumbnail an app covers or crops, as fractions of its width and height.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailGuide {
    pub cropped: bool,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ThumbnailChecks {
    pub issues: Vec<CheckIssue>,
    pub guides: Vec<ThumbnailGuide>,
}

/// Whether files can be saved in `dir` (created if needed) without creating anything.
fn folder_problem(dir: &Path) -> Option<String> {
    let mut existing = dir;
    while !existing.exists() {
        match existing.parent() {
            Some(p) if !p.as_os_str().is_empty() => existing = p,
            _ => break,
        }
    }
    if !existing.is_dir() {
        return Some(format!("“{}” is not a folder.", existing.display()));
    }
    let probe = existing.join(format!(".wordpop-check-{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(probe);
            None
        }
        Err(e) => Some(format!("Videos cannot be saved in “{}”: {e}. Choose another folder in Settings.", dir.display())),
    }
}

/// Everything to know before exporting `rows` with `template`, errors first.
#[tauri::command]
pub async fn check_export(
    state: Shared<'_>,
    template: Template,
    rows: Vec<BTreeMap<String, String>>,
    images_dir: Option<String>,
    output_dir: Option<String>,
) -> CommandResult<Vec<CheckIssue>> {
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || -> CommandResult<Vec<CheckIssue>> {
        let mut issues: Vec<CheckIssue> = Vec::new();
        if crate::state::read(&state.tools).is_none() {
            issues.push(CheckIssue { general: true, level: CheckLevel::Error, message: "FFmpeg was not found, so videos cannot be made. Install it with `brew install ffmpeg`.".to_owned() });
        }
        if let Some(message) = folder_problem(&state.output_dir(output_dir.as_deref())) {
            issues.push(CheckIssue { general: true, level: CheckLevel::Error, message });
        }
        let images = images_dir.map(PathBuf::from);
        issues.extend(check_video(&template, &rows, images.as_deref(), state.lock_renderer().fonts_mut()).into_iter().map(CheckIssue::from));
        // Sounds, fonts and the like that the video refers to but that are gone. Photos are already covered above.
        let project = wordpop_compose::build_project(&template, "Check", &rows, images.as_deref());
        let scenes: Vec<usize> = (0..project.scenes.len()).collect();
        let report = wordpop_rendering::preflight(&project, &scenes, state.asset_roots(None).as_ref());
        let photos: Vec<&String> = rows.iter().filter_map(|r| r.get("image")).filter(|v| !v.is_empty()).collect();
        let about_a_photo = |m: &String| photos.iter().any(|p| m.contains(p.as_str()) || p.rsplit('/').next().is_some_and(|f| m.contains(f)));
        issues.extend(report.errors.into_iter().filter(|m| !about_a_photo(m)).map(|message| CheckIssue { general: false, level: CheckLevel::Error, message }));
        issues.extend(report.warnings.into_iter().map(|message| CheckIssue { general: false, level: CheckLevel::Warning, message }));
        issues.sort_by_key(|i| matches!(i.level, CheckLevel::Warning));
        Ok(issues)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Problems of a thumbnail, and the areas of it that apps cover or crop (to draw as guides).
#[tauri::command]
pub async fn check_thumbnail_request(state: Shared<'_>, request: ThumbnailRequest) -> CommandResult<ThumbnailChecks> {
    let state = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || -> CommandResult<ThumbnailChecks> {
        let picked: Vec<_> = request.picks.iter().filter_map(|&i| request.rows.get(i as usize).cloned()).collect();
        let has_photos = picked.iter().any(|r| r.get("image").is_some_and(|v| !v.is_empty()));
        let mut renderer = state.lock_renderer();
        let thumb = wordpop_compose::build_thumbnail(&request.template, &picked, &request.title, &request.highlight, request.vertical, request.follow, renderer.fonts_mut())
            .ok_or_else(|| format!("“{}” has no thumbnail design yet.", request.template.name))?;
        let max_size = request.template.thumbnail.as_ref().map_or(150.0, |d| if request.vertical { d.title.vertical.max_size } else { d.title.horizontal.max_size });
        let issues = check_thumbnail(&thumb, has_photos, request.vertical, max_size).into_iter().map(CheckIssue::from).collect();
        let guides = guides(request.vertical).into_iter().map(|g| ThumbnailGuide { cropped: g.cropped, label: g.label.to_owned(), x: g.x, y: g.y, width: g.width, height: g.height }).collect();
        Ok(ThumbnailChecks { issues, guides })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// What the user changed on the video (font, colours, background) that its thumbnail can follow.
#[tauri::command]
pub fn thumbnail_follows(template: Template) -> Vec<String> {
    wordpop_compose::follows(&template).labels().into_iter().map(str::to_owned).collect()
}
