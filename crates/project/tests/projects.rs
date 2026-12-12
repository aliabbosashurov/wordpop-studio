//! Project lifecycle, template and batch integration tests.

use wordpop_core::validation::{has_errors, validate_project};
use wordpop_core::{ElementKind, SplitRule};
use wordpop_project::batch::parse_csv;
use wordpop_project::builtin::templates;
use wordpop_project::instantiate::append_items;
use wordpop_project::split::plan_parts;
use wordpop_project::{ProjectStore, TemplateStore, project_from_template, reapply_template, template_from_project};

const CSV: &str = "image,word,pronunciation,definition\n\
pencil.jpg,Pencil,/ˈpensəl/,A tool for writing\n\
whistle.jpg,Whistle,/ˈwɪsəl/,A device used to make a high-pitched sound\n\
suitcase.jpg,Suitcase,/ˈsuːtkeɪs/,A case used for carrying clothes\n";

#[test]
fn builtin_templates_are_valid_and_serializable() {
    for t in templates::all() {
        let project = project_from_template(&t, "check", &[]);
        let issues = validate_project(&project);
        assert!(!has_errors(&issues), "{}: {issues:?}", t.name);
        let json = serde_json::to_vec(&t).unwrap();
        let back = wordpop_project::templates::parse_template(&json, "mem").unwrap();
        assert_eq!(back, t);
    }
}

#[test]
fn csv_rows_become_items_with_bound_images() {
    let rows = parse_csv(CSV).unwrap().rows.into_iter().map(|mut r| {
        let img = r["image"].clone();
        r.insert("image".into(), format!("media/{img}"));
        r
    }).collect::<Vec<_>>();
    let t = templates::clean_educational();
    let p = project_from_template(&t, "Batch", &rows);
    assert_eq!(p.scenes.len(), 3 * 2 + 1, "2 scenes per word + outro");
    let q = &p.scenes[2];
    assert_eq!(q.data["word"], "Whistle");
    let photo = q.elements.iter().find_map(|e| match &e.content { ElementKind::Image(i) => i.source.clone(), _ => None }).unwrap();
    assert_eq!(photo.path, "media/whistle.jpg");
    assert_eq!(p.scenes[2].item_key, p.scenes[3].item_key);
    assert_ne!(p.scenes[0].item_key, p.scenes[2].item_key);

    let parts = plan_parts(&p.scenes, SplitRule::ItemsPerVideo { count: 2 });
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[1], vec![4, 5, 6]);
}

#[test]
fn reapply_and_extract_templates() {
    let rows = parse_csv(CSV).unwrap().rows;
    let mut p = project_from_template(&templates::clean_educational(), "x", &rows);
    let first_key = p.scenes[0].item_key.clone().unwrap();
    let n = reapply_template(&mut p, &templates::playful_vocabulary(), Some(&[first_key]));
    assert_eq!(n, 1);
    assert_eq!(p.scenes.len(), 7);
    assert_eq!(p.scenes[0].data["word"], "Pencil");
    assert!(matches!(p.scenes[0].background.fill, wordpop_core::Fill::LinearGradient { .. }));

    let added = append_items(&mut p, &templates::clean_educational(), &rows[..1]);
    assert_eq!(added, 2);
    assert_eq!(p.scenes.last().unwrap().name, "Complete", "items inserted before the outro");

    let t = template_from_project(&p, "Mine", None);
    assert_eq!(t.item.len(), 2);
    assert_eq!(t.outro.len(), 1);
    assert!(t.item.iter().all(|s| s.data.is_empty() && s.item_key.is_none()));
}

#[test]
fn project_bundle_lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let store = ProjectStore::new(dir.path());
    let mut p = project_from_template(&templates::modern_minimal(), "Lifecycle Test", &[]);
    let bundle = store.create(&p).unwrap();
    assert!(bundle.join("media").is_dir());
    p.scenes[0].name = "Edited".into();
    ProjectStore::save(&bundle, &mut p).unwrap();
    assert_eq!(ProjectStore::load(&bundle).unwrap().scenes[0].name, "Edited");

    // Corrupt main file → recovered from backup.
    ProjectStore::save(&bundle, &mut p).unwrap();
    std::fs::write(bundle.join("project.json"), b"{ broken").unwrap();
    assert_eq!(ProjectStore::load(&bundle).unwrap().id, p.id);

    let copy = store.duplicate(&bundle).unwrap();
    let renamed = ProjectStore::rename(&copy, "Renamed").unwrap();
    assert_ne!(renamed.id, p.id);
    ProjectStore::set_archived(&copy, true).unwrap();
    let list = store.list().unwrap();
    assert_eq!(list.len(), 2);
    assert!(list.iter().any(|s| s.archived && s.name == "Renamed"));
}

#[test]
fn template_store_crud_import_export() {
    let dir = tempfile::tempdir().unwrap();
    let store = TemplateStore::new(dir.path());
    let builtin = templates::all().len();
    assert_eq!(store.list().len(), builtin);
    assert!(store.delete(templates::CLEAN_EDUCATIONAL).is_err());
    let dup = store.duplicate(templates::CLEAN_EDUCATIONAL, Some("My Clean")).unwrap();
    assert!(!dup.builtin);
    let renamed = store.rename(&dup.id, "Renamed").unwrap();
    assert_eq!(store.get(&dup.id).unwrap().name, "Renamed");
    let elsewhere = tempfile::tempdir().unwrap();
    let exported = elsewhere.path().join("shared.json");
    store.export(&renamed.id, &exported).unwrap();
    let imported = store.import(&exported).unwrap();
    assert_ne!(imported.id, renamed.id, "clashing id is replaced");
    store.delete(&renamed.id).unwrap();
    assert_eq!(store.list().len(), builtin + 1, "built-ins + imported copy");
}
