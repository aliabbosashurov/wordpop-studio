//! Developer tool: renders question / answer / closing frames of every built-in template fitted to
//! a canvas, to check a layout by eye. `cargo run --release -p wordpop-rendering --example format_sheet [horizontal|vertical|WxH]`
use std::collections::BTreeMap;
use std::sync::Arc;

use image::{Rgba, RgbaImage, imageops};
use wordpop_core::{AssetRoots, Canvas, FrameRate};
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
    let arg = std::env::args().nth(1).unwrap_or_else(|| "horizontal".to_owned());
    let canvas = match arg.as_str() {
        "horizontal" => Canvas::HORIZONTAL_HD,
        "vertical" => Canvas::VERTICAL_HD,
        wh => {
            let (w, h) = wh.split_once('x').expect("WxH");
            Canvas { width: w.parse().unwrap(), height: h.parse().unwrap(), fps: FrameRate::FPS_30 }
        }
    };
    // A test photo: diagonal gradient with a disc, so cropping and framing are visible.
    let photo = "/tmp/format_sheet_photo.png";
    let mut img = RgbaImage::new(1200, 900);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let (dx, dy) = (x as f32 - 600.0, y as f32 - 450.0);
        *p = if dx * dx + dy * dy < 300.0 * 300.0 { Rgba([230, 60, 50, 255]) } else { Rgba([(x / 6) as u8, 140, (y / 4) as u8, 255]) };
    }
    img.save(photo).unwrap();

    let templates = wordpop_project::builtin::templates::all();
    let scale = 0.3 * 1080.0 / canvas.width.min(canvas.height) as f32;
    let mut rows: Vec<RgbaImage> = Vec::new();
    for t in &templates {
        let t = wordpop_project::reflow::fit_to_canvas(t, canvas);
        let mut row = BTreeMap::new();
        row.insert("word".to_owned(), "Apple".to_owned());
        row.insert("pronunciation".to_owned(), "/ˈæp.əl/".to_owned());
        row.insert("image".to_owned(), photo.to_owned());
        let mut p = wordpop_project::project_from_template(&t, "x", &[row.clone(), row]);
        for s in &mut p.scenes {
            s.data.insert("progress".to_owned(), "2/5".to_owned());
            // The photo slot is bound to the row's `image` value; use it as an absolute file.
            for el in &mut s.elements {
                if let wordpop_core::ElementKind::Image(i) = &mut el.content
                    && el.name == "Photo"
                {
                    i.source = Some(wordpop_core::AssetRef::new(wordpop_core::AssetScope::Absolute, photo));
                }
            }
        }
        let at = [1900.0, 1300.0, 1800.0];
        let n = p.scenes.len();
        let picks = [0, 1, n - 1];
        let mut strip: Vec<RgbaImage> = Vec::new();
        for (i, ms) in picks.iter().zip(at) {
            let f = r.render_scene(&p.canvas, &p.scenes[*i], ms, RenderOptions::export().with_scale(scale)).unwrap();
            strip.push(RgbaImage::from_raw(f.width(), f.height(), f.rgba().to_vec()).unwrap());
        }
        let (w, h) = (strip[0].width(), strip[0].height());
        let mut line = RgbaImage::new(w * 3 + 8, h);
        for (i, im) in strip.iter().enumerate() {
            imageops::overlay(&mut line, im, (i as u32 * (w + 4)) as i64, 0);
        }
        rows.push(line);
    }
    let (w, h) = (rows[0].width(), rows[0].height());
    let per_sheet = 4;
    for (n, chunk) in rows.chunks(per_sheet).enumerate() {
        let mut out = RgbaImage::new(w, (h + 6) * chunk.len() as u32);
        for (i, c) in chunk.iter().enumerate() {
            imageops::overlay(&mut out, c, 0, (i as u32 * (h + 6)) as i64);
        }
        let path = format!("/tmp/format_sheet_{arg}_{n}.png");
        out.save(&path).unwrap();
        println!("wrote {path} ({}x{})", out.width(), out.height());
    }
}
