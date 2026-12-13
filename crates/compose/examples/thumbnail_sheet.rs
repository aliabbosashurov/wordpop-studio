//! Developer tool: renders a template's thumbnail (both shapes) to PNG files.
//! `cargo run --release -p wordpop-compose --example thumbnail_sheet -- <out dir> <photo> [photo ...]`
use std::collections::BTreeMap;
use std::sync::Arc;

use wordpop_core::AssetRoots;
use wordpop_graphics::Renderer;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, photos) = args.split_first().expect("usage: <out dir> <photo>...");
    let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let fonts = wordpop_compose::fonts::load_fonts(&assets, &std::env::temp_dir());
    let mut renderer = Renderer::new(fonts, Arc::new(AssetRoots { builtin: Some(assets), ..AssetRoots::default() }));
    let rows: Vec<BTreeMap<String, String>> = photos.iter().map(|p| BTreeMap::from([("image".to_owned(), p.clone())])).collect();
    for template in wordpop_project::builtin::templates::all().iter().filter(|t| t.thumbnail.is_some()) {
        for vertical in [false, true] {
            let title = std::env::var("TITLE").unwrap_or_else(|_| template.thumbnail.as_ref().unwrap().title.default.clone());
            let thumb = wordpop_compose::build_thumbnail(template, &rows, &title, &[1], vertical, true, renderer.fonts_mut()).unwrap();
            let frame = wordpop_compose::render_thumbnail(&mut renderer, &thumb, 1.0, true).unwrap();
            let name = format!("{}-{}", template.id.trim_start_matches("builtin."), if vertical { "vertical" } else { "horizontal" });
            std::fs::write(format!("{out}/{name}.png"), frame.encode_png().unwrap()).unwrap();
            let jpeg = wordpop_compose::thumbnail_jpeg(&frame).unwrap();
            println!("{name}: {}x{} jpeg {} KB, missing {:?}", frame.width(), frame.height(), jpeg.len() / 1024, frame.diagnostics);
            std::fs::write(format!("{out}/{name}.jpg"), jpeg).unwrap();
        }
    }
}
