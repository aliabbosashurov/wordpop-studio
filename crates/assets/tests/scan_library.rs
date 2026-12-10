//! Scanner integration tests against a temporary library.

use std::path::Path;

use wordpop_assets::{AssetIndex, AssetKind, AssetMeta, AssetStatus, LibraryLayout, ScanOptions, Scanner};
use wordpop_core::AssetScope;

fn bundled_font() -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/heading/Poppins-Bold.ttf")).unwrap()
}

fn png(path: &Path, w: u32, h: u32) {
    image::RgbaImage::from_pixel(w, h, image::Rgba([200, 100, 50, 255])).save(path).unwrap();
}

fn scanner(root: &Path, thumbs: &Path) -> Scanner {
    Scanner::new(
        LibraryLayout::new(root),
        ScanOptions { scope: AssetScope::Library, thumbnails_dir: Some(thumbs.to_path_buf()), skip_folders: Vec::new() },
        None,
    )
}

#[test]
fn discovers_classifies_and_tracks_changes() {
    let lib = tempfile::tempdir().unwrap();
    let thumbs = tempfile::tempdir().unwrap();
    let root = lib.path();
    LibraryLayout::new(root).ensure_structure().unwrap();
    std::fs::write(root.join("Fonts/Heading/Poppins-Bold.ttf"), bundled_font()).unwrap();
    std::fs::write(root.join("Fonts/Body/broken.ttf"), b"not a font").unwrap();
    png(&root.join("Backgrounds/Images/paper.png"), 800, 1200);
    png(&root.join("Images/pencil.png"), 64, 64);
    std::fs::write(root.join("Backgrounds/Solid/warm.json"), r##"{"type":"solid","color":"#FAF6EE"}"##).unwrap();
    std::fs::write(root.join("Sounds/Timer/tick.wav"), b"RIFF....").unwrap();
    std::fs::write(root.join("Sounds/Timer/.DS_Store"), b"").unwrap();
    std::fs::write(root.join("Fonts/Heading/readme.txt"), b"ignored").unwrap();

    let s = scanner(root, thumbs.path());
    let (index, summary) = s.scan(&AssetIndex::default());
    assert_eq!(summary.added, 6, "{:?}", index.entries.keys().collect::<Vec<_>>());
    assert_eq!(summary.invalid, 1);

    let font = &index.entries["Fonts/Heading/Poppins-Bold.ttf"];
    assert_eq!(font.kind, AssetKind::Font);
    assert_eq!(font.category, "heading");
    assert!(matches!(&font.meta, AssetMeta::Font { faces } if faces[0].family == "Poppins"));
    assert!(font.thumbnail.as_ref().is_some_and(|t| Path::new(t).is_file()), "font specimen rendered");

    let bg = &index.entries["Backgrounds/Images/paper.png"];
    assert_eq!(bg.meta, AssetMeta::Image { width: 800, height: 1200 });
    assert!(bg.thumbnail.is_some());
    assert!(matches!(index.entries["Backgrounds/Solid/warm.json"].meta, AssetMeta::FillPreset { .. }));
    assert!(matches!(index.entries["Fonts/Body/broken.ttf"].status, AssetStatus::Invalid { .. }));

    // Second scan with no changes reuses everything.
    let (index2, summary2) = s.scan(&index);
    assert_eq!(summary2.unchanged, 6);
    assert_eq!(index2.entries.len(), 6);

    // Rename keeps the asset id; deletion is reported.
    let id = index2.entries["Images/pencil.png"].id.clone();
    std::fs::rename(root.join("Images/pencil.png"), root.join("Images/pencil-2.png")).unwrap();
    std::fs::remove_file(root.join("Sounds/Timer/tick.wav")).unwrap();
    let (index3, summary3) = s.scan(&index2);
    assert_eq!((summary3.renamed, summary3.removed), (1, 1));
    assert_eq!(index3.entries["Images/pencil-2.png"].id, id);
}

#[test]
fn flags_duplicates_and_disambiguates_names() {
    let lib = tempfile::tempdir().unwrap();
    let thumbs = tempfile::tempdir().unwrap();
    let root = lib.path();
    LibraryLayout::new(root).ensure_structure().unwrap();
    png(&root.join("Backgrounds/Images/a.png"), 10, 10);
    png(&root.join("Backgrounds/Gradients/a.png"), 10, 10);
    let (index, _) = scanner(root, thumbs.path()).scan(&AssetIndex::default());
    let dupes = index.entries.values().filter(|e| e.duplicate_of.is_some()).count();
    assert_eq!(dupes, 1);
    assert!(index.entries.values().all(|e| e.display_name.contains("—")));
}

#[test]
fn index_round_trips_and_tolerates_corruption() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.json");
    std::fs::write(&path, b"{corrupt").unwrap();
    let idx = AssetIndex::load_or_default(&path);
    assert!(idx.entries.is_empty());
    idx.save(&path).unwrap();
    assert_eq!(AssetIndex::load_or_default(&path), idx);
}
