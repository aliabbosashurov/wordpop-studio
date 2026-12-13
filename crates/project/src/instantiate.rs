//! Turning templates into projects and back.

use std::collections::BTreeMap;

use wordpop_core::{
    AssetRef, ElementKind, PROJECT_SCHEMA_VERSION, Project, Scene, TEMPLATE_FORMAT_VERSION, Template, new_id,
};

use crate::now_rfc3339;

/// One row of item data (e.g. one vocabulary word): field → value.
/// Well-known fields: `word`, `pronunciation`, `definition`, `image`.
pub type DataRow = BTreeMap<String, String>;

/// Clones a blueprint scene with fresh ids, attaching `data` and binding
/// image slots to data fields.
#[must_use]
pub fn instantiate_scene(blueprint: &Scene, item_key: Option<&str>, data: &DataRow) -> Scene {
    let mut scene = blueprint.clone();
    scene.id = new_id();
    scene.item_key = item_key.map(str::to_owned);
    for (k, v) in data {
        scene.data.insert(k.clone(), v.clone());
    }
    for el in &mut scene.elements {
        el.id = new_id();
        if let ElementKind::Image(img) = &mut el.content
            && let Some(value) = img.binding.as_ref().and_then(|field| data.get(field)).filter(|v| !v.is_empty())
        {
            img.source = Some(AssetRef::project(value.clone()));
            img.original = None;
        }
    }
    for clip in &mut scene.audio {
        clip.id = new_id();
    }
    scene
}

fn item_scenes(template: &Template, row: &DataRow) -> Vec<Scene> {
    let key = new_id();
    template.item.iter().map(|bp| instantiate_scene(bp, Some(&key), row)).collect()
}

/// Creates a project from `template` with one item per row. With no rows the
/// template's sample data is used, so a new project is never empty.
#[must_use]
pub fn project_from_template(template: &Template, name: &str, rows: &[DataRow]) -> Project {
    let sample = [template.sample.clone()];
    let rows = if rows.is_empty() { &sample[..] } else { rows };
    let empty = DataRow::new();
    let mut scenes: Vec<Scene> = template.intro.iter().map(|s| instantiate_scene(s, None, &empty)).collect();
    for row in rows {
        scenes.extend(item_scenes(template, row));
    }
    scenes.extend(template.outro.iter().map(|s| instantiate_scene(s, None, &empty)));
    let now = now_rfc3339();
    Project {
        schema_version: PROJECT_SCHEMA_VERSION,
        id: new_id(),
        name: name.to_owned(),
        created_at: now.clone(),
        updated_at: now,
        canvas: template.canvas,
        template_id: Some(template.id.clone()),
        scenes,
        music: template.music.iter().cloned().map(|mut c| {
            c.id = new_id();
            c
        }).collect(),
        export: wordpop_core::ExportSettings::default(),
        archived: false,
    }
}

/// Inserts new items (from rows) before the project's trailing outro scenes.
pub fn append_items(project: &mut Project, template: &Template, rows: &[DataRow]) -> usize {
    let insert_at = project.scenes.iter().rposition(|s| s.item_key.is_some()).map_or_else(
        || project.scenes.len() - template.outro.len().min(project.scenes.len()),
        |i| i + 1,
    );
    let new: Vec<Scene> = rows.iter().flat_map(|row| item_scenes(template, row)).collect();
    let count = new.len();
    project.scenes.splice(insert_at..insert_at, new);
    count
}

/// Re-generates the scenes of items from `template`, keeping each item's
/// data. `only` restricts the operation to the given item keys.
/// Returns the number of items updated.
pub fn reapply_template(project: &mut Project, template: &Template, only: Option<&[String]>) -> usize {
    let mut out = Vec::with_capacity(project.scenes.len());
    let mut updated = 0;
    let mut i = 0;
    while i < project.scenes.len() {
        let Some(key) = project.scenes[i].item_key.clone() else {
            out.push(project.scenes[i].clone());
            i += 1;
            continue;
        };
        let end = project.scenes[i..].iter().position(|s| s.item_key.as_deref() != Some(&key)).map_or(project.scenes.len(), |n| i + n);
        let selected = only.is_none_or(|keys| keys.contains(&key));
        if selected {
            let mut data = DataRow::new();
            for s in &project.scenes[i..end] {
                for (k, v) in &s.data {
                    data.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
            // Keep the image that is actually displayed, even if it was picked
            // manually rather than through a data field.
            if !data.contains_key("image")
                && let Some(src) = project.scenes[i..end].iter().flat_map(|s| &s.elements).find_map(|e| match &e.content {
                    ElementKind::Image(img) if img.binding.is_some() => img.source.clone(),
                    _ => None,
                })
            {
                data.insert("image".to_owned(), src.path);
            }
            out.extend(template.item.iter().map(|bp| instantiate_scene(bp, Some(&key), &data)));
            updated += 1;
        } else {
            out.extend_from_slice(&project.scenes[i..end]);
        }
        i = end;
    }
    project.scenes = out;
    project.template_id = Some(template.id.clone());
    updated
}

/// Extracts a template from a project: scenes before the first item become
/// the intro, the first item's scenes the item blueprint, scenes after the
/// last item the outro. Bound image slots are emptied.
#[must_use]
pub fn template_from_project(project: &Project, name: &str, base: Option<&Template>) -> Template {
    let first_item = project.scenes.iter().position(|s| s.item_key.is_some());
    let (intro, item, outro) = match first_item {
        None => (Vec::new(), project.scenes.clone(), Vec::new()),
        Some(start) => {
            let key = project.scenes[start].item_key.clone();
            let end = project.scenes[start..].iter().position(|s| s.item_key != key).map_or(project.scenes.len(), |n| start + n);
            let last = project.scenes.iter().rposition(|s| s.item_key.is_some()).map_or(end, |i| i + 1);
            (project.scenes[..start].to_vec(), project.scenes[start..end].to_vec(), project.scenes[last..].to_vec())
        }
    };
    let sample = item.first().map(|s| s.data.clone()).unwrap_or_default();
    let clean = |mut s: Scene| {
        s.item_key = None;
        s.data.clear();
        for el in &mut s.elements {
            if let ElementKind::Image(img) = &mut el.content
                && img.binding.is_some()
            {
                img.source = None;
                img.original = None;
            }
        }
        s
    };
    Template {
        format_version: TEMPLATE_FORMAT_VERSION,
        id: format!("user.{}", new_id()),
        name: name.to_owned(),
        description: format!("Created from project “{}”", project.name),
        builtin: false,
        canvas: project.canvas,
        theme: base.map_or_else(crate::builtin::templates::default_theme, |t| t.theme.clone()),
        intro: intro.into_iter().map(clean).collect(),
        item: item.into_iter().map(clean).collect(),
        outro: outro.into_iter().map(clean).collect(),
        music: project.music.clone(),
        sample,
        thumbnail: base.and_then(|t| t.thumbnail.clone()),
    }
}
