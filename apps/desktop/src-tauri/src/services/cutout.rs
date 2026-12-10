//! Background removal, configured from the app settings (logic lives in `wordpop-compose`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use wordpop_compose::cutout::{Config, Tool};

use crate::paths::AppPaths;
use crate::settings::{AppSettings, BackgroundRemovalMode};

fn config(paths: &AppPaths, settings: &AppSettings) -> Config {
    let cfg = &settings.background_removal;
    let tool = match cfg.mode {
        BackgroundRemovalMode::Vision => Tool::Vision,
        BackgroundRemovalMode::Command => Tool::Command(cfg.command.clone()),
    };
    Config { cache_dir: paths.cache.clone(), tool }
}

pub fn cut_out(paths: &AppPaths, settings: &AppSettings, input: &Path) -> Result<PathBuf, String> {
    wordpop_compose::cutout::cut_out(&config(paths, settings), input)
}

pub fn prepare_rows(paths: &AppPaths, settings: &AppSettings, rows: &[BTreeMap<String, String>], images_dir: Option<&Path>) -> Vec<BTreeMap<String, String>> {
    wordpop_compose::cutout::prepare_rows(&config(paths, settings), rows, images_dir)
}
