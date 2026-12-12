//! Developer tool: renders question / answer / closing frames of every built-in
//! template (with a test photo and a cut-out) with 9:16 safe-zone guides.
//! `cargo run --release -p wordpop-rendering --example template_sheet`
use std::collections::BTreeMap;
use std::sync::Arc;

use image::{Rgba, RgbaImage, imageops};
use wordpop_core::{AssetRef, AssetRoots, AssetScope, ElementKind, Fit};
use wordpop_graphics::{FontLibrary, RenderOptions, Renderer};

fn main() {
    let assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut fonts = FontLibrary::empty();
    for dir in ["heading", "body", "decorative"] {
        for e in std::fs::read_dir(assets.join("fonts").join(dir)).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "ttf") {
                let _ = fonts.load_file(&e.path());
            }
        }
    }
    let mut r = Renderer::new(fonts, Arc::new(AssetRoots { builtin: Some(assets), ..AssetRoots::default() }));
    let skip: usize = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
    let templates: Vec<_> = wordpop_project::builtin::templates::all().into_iter().skip(skip).collect();
    let scale = 0.28;
    for (sheet, cutout) in [("photo", false), ("cutout", true)] {
        let mut cols: Vec<RgbaImage> = Vec::new();
        for t in &templates {
            let mut row = BTreeMap::new();
            row.insert("word".to_owned(), "Refrigerator".to_owned());
            row.insert("pronunciation".to_owned(), "/rɪˈfrɪdʒəreɪtər/".to_owned());
            row.insert("image".to_owned(), if cutout { "/tmp/apple_cut.png" } else { "/tmp/apple_test.png" }.to_owned());
            if cutout {
                row.insert("remove_bg".to_owned(), "1".to_owned());
            }
            let mut p = wordpop_project::project_from_template(t, "x", &[row]);
            for scene in &mut p.scenes {
                scene.data.insert("progress".to_owned(), "2/5".to_owned());
                let cut = scene.data.get("remove_bg").is_some_and(|v| v == "1");
                let img = scene.data.get("image").cloned();
                for el in &mut scene.elements {
                    if cut && (el.name == "Photo card" || el.name == "Photo tape") {
                        el.visible = false;
                    }
                    if let ElementKind::Image(i) = &mut el.content && el.name == "Photo" {
                        if let Some(path) = &img {
                            i.source = Some(AssetRef::new(AssetScope::Absolute, path.clone()));
                        }
                        if cut {
                            i.fit = Fit::Contain;
                            i.border = None;
                            i.shadow = None;
                            i.corner_radius = 0.0;
                        }
                    }
                }
            }
            let q_at: f64 = std::env::var("SHEET_T").ok().and_then(|v| v.parse().ok()).unwrap_or(1900.0);
            let at = [q_at, 1300.0, 1800.0];
            let mut strip: Vec<RgbaImage> = Vec::new();
            for (scene, ms) in p.scenes.iter().zip(at) {
                let f = r.render_scene(&p.canvas, scene, ms, RenderOptions::export().with_scale(scale)).unwrap();
                let mut img = RgbaImage::from_raw(f.width(), f.height(), f.rgba().to_vec()).unwrap();
                let (w, h) = (img.width(), img.height());
                let red = Rgba([255, 0, 60, 255]);
                for x in 0..w {
                    img.put_pixel(x, (200.0 * scale) as u32, red);
                    img.put_pixel(x, (1470.0 * scale) as u32, red);
                }
                for y in (1000.0 * scale) as u32..h {
                    img.put_pixel((940.0 * scale) as u32, y, red);
                }
                strip.push(img);
            }
            let w = strip[0].width();
            let h = strip[0].height();
            let mut col = RgbaImage::new(w, h * 3 + 8);
            for (i, im) in strip.iter().enumerate() {
                imageops::overlay(&mut col, im, 0, (i as u32 * (h + 4)) as i64);
            }
            cols.push(col);
        }
        let w = cols[0].width();
        let h = cols[0].height();
        let mut out = RgbaImage::new((w + 6) * cols.len() as u32, h);
        for (i, c) in cols.iter().enumerate() {
            imageops::overlay(&mut out, c, (i as u32 * (w + 6)) as i64, 0);
        }
        out.save(format!("/tmp/template_sheet_{sheet}.png")).unwrap();
        println!("wrote /tmp/template_sheet_{sheet}.png ({}x{})", out.width(), out.height());
    }
}
