//! Optional background removal for photos.
//!
//! Runs a *local* tool: Apple's on-device Vision framework through a tiny
//! helper (compiled once, cached), or a user-configured command such as
//! `rembg i {input} {output}`. Results are cached by file identity, so a photo
//! is processed once and preview and export share the same cut-out.

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::build::Row;

const HELPER_SOURCE: &str = include_str!("../helpers/removebg.swift");
const SWIFTC: &str = "/usr/bin/swiftc";

/// Serializes processing so a burst of preview frames never runs the tool twice.
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tool {
    /// Apple Vision foreground segmentation (macOS 14+).
    Vision,
    /// A command line with `{input}` and `{output}` placeholders.
    Command(String),
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Application cache directory (cut-outs and the compiled helper live below it).
    pub cache_dir: PathBuf,
    pub tool: Tool,
}

fn hash_of(parts: &[&dyn std::fmt::Debug]) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for p in parts {
        format!("{p:?}").hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

fn helper_binary(cache: &Path) -> Result<PathBuf, String> {
    let dir = cache.join("bin");
    let bin = dir.join(format!("removebg-{}", hash_of(&[&HELPER_SOURCE])));
    if bin.is_file() {
        return Ok(bin);
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let src = dir.join("removebg.swift");
    std::fs::write(&src, HELPER_SOURCE).map_err(|e| e.to_string())?;
    let out = Command::new(SWIFTC)
        .args(["-O"])
        .arg(&src)
        .arg("-o")
        .arg(&bin)
        .output()
        .map_err(|_| "Background removal needs the Xcode Command Line Tools (run `xcode-select --install`), or set a custom command in settings.".to_owned())?;
    if !out.status.success() {
        return Err(format!("Could not prepare background removal: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(bin)
}

fn quote(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\'', "'\\''"))
}

/// Returns a PNG with the main object cut out of `input` (cached).
pub fn cut_out(cfg: &Config, input: &Path) -> Result<PathBuf, String> {
    let meta = std::fs::metadata(input).map_err(|_| format!("Image not found: {}", input.display()))?;
    let stamp = meta.modified().ok();
    let key = hash_of(&[&input, &meta.len(), &stamp, &cfg.tool]);
    let dir = cfg.cache_dir.join("cutouts");
    let out = dir.join(format!("{key}.png"));
    if out.is_file() {
        return Ok(out);
    }
    let _guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if out.is_file() {
        return Ok(out);
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{key}.tmp.png"));
    let result = match &cfg.tool {
        Tool::Vision => Command::new(helper_binary(&cfg.cache_dir)?).arg(input).arg(&tmp).output(),
        Tool::Command(cmd) => {
            if cmd.trim().is_empty() {
                return Err("No background removal command is configured.".to_owned());
            }
            let line = cmd.replace("{input}", &quote(input)).replace("{output}", &quote(&tmp));
            Command::new("/bin/sh").arg("-c").arg(line).output()
        }
    }
    .map_err(|e| format!("Could not run background removal: {e}"))?;
    if !result.status.success() || !tmp.is_file() {
        let _ = std::fs::remove_file(&tmp);
        let msg = String::from_utf8_lossy(&result.stderr);
        return Err(if msg.trim().is_empty() { "Background removal failed.".to_owned() } else { msg.trim().to_owned() });
    }
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Replaces the `image` of every entry that has `remove_bg` set with its
/// cut-out. If a cut-out cannot be made the entry falls back to the original
/// photo (and loses the flag) so previews and exports never fail because of it.
/// Failures are returned as warnings.
pub fn prepare_rows_with_warnings(cfg: &Config, rows: &[Row], images_dir: Option<&Path>) -> (Vec<Row>, Vec<String>) {
    let mut warnings = Vec::new();
    let out = rows
        .iter()
        .map(|row| {
            let mut row = row.clone();
            if row.get("remove_bg").is_none_or(|v| v != "1") {
                return row;
            }
            let word = row.get("word").cloned().unwrap_or_default();
            let path = row.get("image").filter(|v| !v.is_empty()).map(PathBuf::from).map(|p| {
                if p.is_absolute() { p } else { images_dir.map_or(p.clone(), |d| d.join(&p)) }
            });
            match path.filter(|p| p.is_file()).map(|p| cut_out(cfg, &p)) {
                Some(Ok(png)) => {
                    row.insert("image".to_owned(), png.to_string_lossy().into_owned());
                }
                Some(Err(e)) => {
                    tracing::warn!(%e, "background removal failed; using the original photo");
                    warnings.push(format!("“{word}”: background removal failed ({e}); used the original photo"));
                    row.remove("remove_bg");
                }
                None => {
                    warnings.push(format!("“{word}”: no image to remove the background from"));
                    row.remove("remove_bg");
                }
            }
            row
        })
        .collect();
    (out, warnings)
}

/// Like [`prepare_rows_with_warnings`], discarding the warnings.
pub fn prepare_rows(cfg: &Config, rows: &[Row], images_dir: Option<&Path>) -> Vec<Row> {
    prepare_rows_with_warnings(cfg, rows, images_dir).0
}
