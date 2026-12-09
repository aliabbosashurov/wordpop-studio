//! Project bundles on disk.
//!
//! ```text
//! <Projects>/<slug>-<id>.wordpop/
//! ├── project.json       versioned document (no binary data)
//! ├── project.json.bak   previous save, used for recovery
//! ├── cover.png          optional thumbnail of the first scene
//! ├── media/             imported photos and audio (referenced as scope=project)
//! └── processed/         derived files, e.g. background-removed PNGs
//! ```

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::Project;

use crate::migrate::migrate_project;
use crate::{ProjectError, Result, now_rfc3339, slugify, write_atomic};

pub const BUNDLE_EXTENSION: &str = "wordpop";
pub const PROJECT_FILE: &str = "project.json";
pub const BACKUP_FILE: &str = "project.json.bak";
pub const MEDIA_DIR: &str = "media";
pub const PROCESSED_DIR: &str = "processed";
pub const COVER_FILE: &str = "cover.png";

/// Lightweight listing information for the project browser.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    /// Absolute path of the bundle directory.
    pub path: String,
    pub created_at: String,
    pub updated_at: String,
    pub scene_count: u32,
    pub duration_ms: u32,
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cover: Option<String>,
}

/// Manages the bundles inside one projects directory.
#[derive(Debug, Clone)]
pub struct ProjectStore {
    root: PathBuf,
}

impl ProjectStore {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn summarize(bundle: &Path, p: &Project) -> ProjectSummary {
        let cover = bundle.join(COVER_FILE);
        ProjectSummary {
            id: p.id.clone(),
            name: p.name.clone(),
            path: bundle.to_string_lossy().into_owned(),
            created_at: p.created_at.clone(),
            updated_at: p.updated_at.clone(),
            scene_count: u32::try_from(p.scenes.len()).unwrap_or(u32::MAX),
            duration_ms: p.duration_ms(),
            archived: p.archived,
            cover: cover.is_file().then(|| cover.to_string_lossy().into_owned()),
        }
    }

    /// Lists every readable bundle, most recently updated first. Unreadable
    /// bundles are skipped with a warning.
    pub fn list(&self) -> Result<Vec<ProjectSummary>> {
        let Ok(dir) = std::fs::read_dir(&self.root) else { return Ok(Vec::new()) };
        let mut out = Vec::new();
        for entry in dir.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != BUNDLE_EXTENSION) || !path.is_dir() {
                continue;
            }
            match Self::load(&path) {
                Ok(p) => out.push(Self::summarize(&path, &p)),
                Err(err) => tracing::warn!(path = %path.display(), %err, "skipping unreadable project"),
            }
        }
        out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(out)
    }

    fn bundle_path_for(&self, project: &Project) -> PathBuf {
        let short: String = project.id.chars().take(8).collect();
        self.root.join(format!("{}-{short}.{BUNDLE_EXTENSION}", slugify(&project.name)))
    }

    /// Creates a new bundle for `project` and returns its path.
    pub fn create(&self, project: &Project) -> Result<PathBuf> {
        let bundle = self.bundle_path_for(project);
        if bundle.exists() {
            return Err(ProjectError::Rejected(format!("{} already exists", bundle.display())));
        }
        for dir in [MEDIA_DIR, PROCESSED_DIR] {
            let d = bundle.join(dir);
            std::fs::create_dir_all(&d).map_err(|e| ProjectError::io(&d, e))?;
        }
        write_atomic(&bundle.join(PROJECT_FILE), &to_json(project)?)?;
        Ok(bundle)
    }

    fn read(path: &Path) -> Result<Project> {
        let bytes = std::fs::read(path).map_err(|e| ProjectError::io(path, e))?;
        let doc = serde_json::from_slice(&bytes)
            .map_err(|e| ProjectError::Invalid { path: path.display().to_string(), message: e.to_string() })?;
        migrate_project(doc, &path.display().to_string())
    }

    /// Loads a bundle, falling back to the backup copy if the main file is
    /// unreadable (e.g. after a crash mid-write on a foreign filesystem).
    pub fn load(bundle: &Path) -> Result<Project> {
        let main = bundle.join(PROJECT_FILE);
        match Self::read(&main) {
            Ok(p) => Ok(p),
            Err(err @ ProjectError::TooNew { .. }) => Err(err),
            Err(err) => {
                let backup = bundle.join(BACKUP_FILE);
                if backup.is_file() {
                    tracing::warn!(%err, "project.json unreadable, recovering from backup");
                    Self::read(&backup)
                } else {
                    Err(err)
                }
            }
        }
    }

    /// Saves `project` into `bundle`, keeping the previous version as a backup.
    /// Updates `updated_at`.
    pub fn save(bundle: &Path, project: &mut Project) -> Result<()> {
        project.updated_at = now_rfc3339();
        let main = bundle.join(PROJECT_FILE);
        if main.is_file() {
            let backup = bundle.join(BACKUP_FILE);
            std::fs::copy(&main, &backup).map_err(|e| ProjectError::io(&backup, e))?;
        }
        write_atomic(&main, &to_json(project)?)
    }

    /// Copies a bundle (including media) under a new name and id.
    pub fn save_as(&self, source_bundle: &Path, project: &Project, new_name: &str) -> Result<(PathBuf, Project)> {
        let mut copy = project.clone();
        copy.id = wordpop_core::new_id();
        copy.name = new_name.to_owned();
        copy.created_at = now_rfc3339();
        copy.updated_at.clone_from(&copy.created_at);
        let target = self.create(&copy)?;
        for dir in [MEDIA_DIR, PROCESSED_DIR] {
            copy_dir(&source_bundle.join(dir), &target.join(dir))?;
        }
        let cover = source_bundle.join(COVER_FILE);
        if cover.is_file() {
            std::fs::copy(&cover, target.join(COVER_FILE)).map_err(|e| ProjectError::io(&cover, e))?;
        }
        Ok((target, copy))
    }

    /// Duplicates a bundle as “<name> copy”.
    pub fn duplicate(&self, bundle: &Path) -> Result<PathBuf> {
        let project = Self::load(bundle)?;
        let name = format!("{} copy", project.name);
        self.save_as(bundle, &project, &name).map(|(path, _)| path)
    }

    /// Renames the project (the bundle directory keeps its path).
    pub fn rename(bundle: &Path, new_name: &str) -> Result<Project> {
        let name = new_name.trim();
        if name.is_empty() {
            return Err(ProjectError::Rejected("project name cannot be empty".to_owned()));
        }
        let mut project = Self::load(bundle)?;
        name.clone_into(&mut project.name);
        Self::save(bundle, &mut project)?;
        Ok(project)
    }

    /// Archives or restores a project. Archived projects stay on disk but are
    /// hidden from the default project list.
    pub fn set_archived(bundle: &Path, archived: bool) -> Result<Project> {
        let mut project = Self::load(bundle)?;
        project.archived = archived;
        Self::save(bundle, &mut project)?;
        Ok(project)
    }
}

fn to_json(project: &Project) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(project).map_err(|e| ProjectError::Invalid { path: project.name.clone(), message: e.to_string() })
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).map_err(|e| ProjectError::io(to, e))?;
    let Ok(entries) = std::fs::read_dir(from) else { return Ok(()) };
    for entry in entries.flatten() {
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst).map_err(|e| ProjectError::io(&src, e))?;
        }
    }
    Ok(())
}
