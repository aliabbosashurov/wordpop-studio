//! Discovery of the `ffmpeg` and `ffprobe` executables.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{MediaError, Result};

/// Validated FFmpeg installation and its relevant capabilities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FfmpegTools {
    #[ts(type = "string")]
    pub ffmpeg: PathBuf,
    #[ts(type = "string")]
    pub ffprobe: PathBuf,
    /// First line of `ffmpeg -version`.
    pub version: String,
    pub has_libx264: bool,
    pub has_videotoolbox: bool,
    /// Whether the build is GPL-licensed (`--enable-gpl`), see `docs/RENDERING.md`.
    pub gpl: bool,
}

/// Well-known install locations. macOS apps launched from Finder do not
/// inherit the shell `PATH`, so Homebrew/MacPorts paths are listed explicitly.
const STANDARD_DIRS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin", "/usr/bin"];

fn candidates(custom: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(c) = custom {
        if c.is_dir() {
            dirs.push(c.to_path_buf());
        } else if let Some(parent) = c.parent() {
            dirs.push(parent.to_path_buf());
        }
    }
    // A sidecar next to the executable (Contents/MacOS in a bundle).
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        dirs.push(dir.to_path_buf());
    }
    dirs.extend(STANDARD_DIRS.iter().map(PathBuf::from));
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.dedup();
    dirs
}

fn run(program: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Finds a working FFmpeg + FFprobe pair. `custom` may point at the
/// `ffmpeg` binary or the directory that contains it.
pub fn locate_tools(custom: Option<&Path>) -> Result<FfmpegTools> {
    for dir in candidates(custom) {
        let ffmpeg = match custom {
            Some(c) if c.is_file() && c.parent() == Some(dir.as_path()) => c.to_path_buf(),
            _ => dir.join("ffmpeg"),
        };
        let ffprobe = dir.join("ffprobe");
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            continue;
        }
        let Some(version_out) = run(&ffmpeg, &["-hide_banner", "-version"]).or_else(|| run(&ffmpeg, &["-version"])) else { continue };
        if run(&ffprobe, &["-version"]).is_none() {
            continue;
        }
        let encoders = run(&ffmpeg, &["-hide_banner", "-encoders"]).unwrap_or_default();
        let version = version_out.lines().next().unwrap_or("ffmpeg").to_owned();
        return Ok(FfmpegTools {
            has_libx264: encoders.contains(" libx264 "),
            has_videotoolbox: encoders.contains(" h264_videotoolbox "),
            gpl: version_out.contains("--enable-gpl"),
            ffmpeg,
            ffprobe,
            version,
        });
    }
    Err(MediaError::NotFound)
}
