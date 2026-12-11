use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use wordpop_core::{AssetRef, AssetScope, ElementKind, Fit, Project, Template};

/// One question: `word`, `pronunciation`, `image`, `remove_bg` ("1"), `fit` (`fill`/`fit`/`stretch`).
pub type Row = BTreeMap<String, String>;

/// Instantiates `template` with one question/answer pair per row. Image values
/// that are absolute paths (or file names inside `images_dir`) are bound as
/// absolute references, so photos work without copying them into a bundle.
pub fn build_project(template: &Template, name: &str, rows: &[Row], images_dir: Option<&Path>) -> Project {
    let mut project = wordpop_project::project_from_template(template, name, rows);
    // Question counter ("2/5"): hidden when the video has a single question.
    let mut keys: Vec<String> = Vec::new();
    for scene in &project.scenes {
        if let Some(k) = &scene.item_key
            && !keys.contains(k)
        {
            keys.push(k.clone());
        }
    }
    for scene in &mut project.scenes {
        let Some(pos) = scene.item_key.as_ref().and_then(|k| keys.iter().position(|x| x == k)) else { continue };
        scene.data.insert("progress".to_owned(), format!("{}/{}", pos + 1, keys.len()));
        if keys.len() < 2 {
            for el in scene.elements.iter_mut().filter(|e| e.name == "Progress") {
                el.visible = false;
            }
        }
    }
    for scene in &mut project.scenes {
        let data = scene.data.clone();
        // A cut-out sits directly on the video background: no card, frame or crop behind it.
        if data.get("remove_bg").is_some_and(|v| v == "1") {
            for el in &mut scene.elements {
                if el.name == "Photo card" || el.name == "Photo tape" {
                    el.visible = false;
                }
                if let ElementKind::Image(img) = &mut el.content
                    && el.name == "Photo"
                {
                    img.fit = Fit::Contain;
                    img.border = None;
                    img.shadow = None;
                    img.corner_radius = 0.0;
                }
            }
        }
        // An explicit per-photo fit (`fill`, `fit`, `stretch`) wins, also for cut-outs.
        let fit = match data.get("fit").map(|v| v.trim().to_lowercase()).as_deref() {
            Some("fill" | "cover") => Some(Fit::Cover),
            Some("fit" | "contain") => Some(Fit::Contain),
            Some("stretch") => Some(Fit::Stretch),
            _ => None,
        };
        if let Some(fit) = fit {
            for el in scene.elements.iter_mut().filter(|e| e.name == "Photo") {
                if let ElementKind::Image(img) = &mut el.content {
                    img.fit = fit;
                }
            }
        }
        for el in &mut scene.elements {
            let ElementKind::Image(img) = &mut el.content else { continue };
            let Some(value) = img.binding.as_ref().and_then(|b| data.get(b)).filter(|v| !v.is_empty()) else { continue };
            let path = PathBuf::from(value);
            let path = if path.is_absolute() { path } else { images_dir.map_or(path.clone(), |d| d.join(&path)) };
            if path.is_absolute() {
                img.source = Some(AssetRef::new(AssetScope::Absolute, path.to_string_lossy()));
            }
        }
    }
    project
}

/// Sets the language flag (`us`, `de`, `fr`, …) on every scene of `template`.
pub fn set_flag(template: &mut Template, code: &str) {
    let path = format!("flags/{code}.png");
    for scene in template.intro.iter_mut().chain(&mut template.item).chain(&mut template.outro) {
        for el in scene.elements.iter_mut().filter(|e| e.name == "Flag") {
            if let ElementKind::Image(img) = &mut el.content {
                img.source = Some(AssetRef::new(AssetScope::Builtin, path.clone()));
            }
        }
    }
}
