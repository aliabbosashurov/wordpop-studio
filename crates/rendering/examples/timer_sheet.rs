//! Developer tool: renders every timer preset at several moments and writes a
//! contact sheet to /tmp/timer_sheet.png. Also reports render speed.
use std::sync::Arc;
use std::time::Instant;

use image::{RgbaImage, imageops};
use wordpop_core::{AssetRoots, ElementKind, TimerPreset};
use wordpop_graphics::{FontLibrary, RenderOptions, Renderer};
use wordpop_project::builtin::templates::clean_educational;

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
    let roots = AssetRoots { builtin: Some(assets), ..AssetRoots::default() };
    let mut r = Renderer::new(fonts, Arc::new(roots));
    let template = clean_educational();
    let canvas = template.canvas;
    let times = [0.0, 300.0, 700.0, 1400.0, 2400.0, 3100.0, 3400.0, 3900.0];
    let scale = 0.25;
    let (w, h) = Renderer::output_size(&canvas, scale);
    let mut sheet = RgbaImage::new(w * times.len() as u32, 360 * TimerPreset::ALL.len() as u32);
    let started = Instant::now();
    let mut frames = 0;
    for (row, preset) in TimerPreset::ALL.iter().enumerate() {
        let mut scene = template.item[0].clone();
        for el in &mut scene.elements {
            if let ElementKind::Timer(t) = &mut el.content {
                t.preset = *preset;
            }
        }
        for (col, t) in times.iter().enumerate() {
            let f = r.render_scene(&canvas, &scene, *t, RenderOptions::export().with_scale(scale)).unwrap();
            frames += 1;
            let img = RgbaImage::from_raw(f.width(), f.height(), f.rgba().to_vec()).unwrap();
            // keep only the timer band (y 1450..1820 of 1920)
            let crop = imageops::crop_imm(&img, 0, (1450.0 * scale) as u32, w, (370.0 * scale) as u32).to_image();
            imageops::overlay(&mut sheet, &crop, (col as u32 * w) as i64, (row as u32 * 360) as i64);
        }
    }
    println!("{frames} frames at {w}x{h} in {:?}", started.elapsed());
    sheet.save("/tmp/timer_sheet.png").unwrap();
    let answer = template.item[1].clone();
    for (label, sc) in [("preview 0.5", 0.5f32), ("export 1.0", 1.0)] {
        let _ = r.render_scene(&canvas, &answer, 2000.0, RenderOptions::export().with_scale(sc));
        let t0 = Instant::now();
        for i in 0..10 {
            let _ = r.render_scene(&canvas, &answer, 1500.0 + i as f64 * 33.0, RenderOptions::export().with_scale(sc)).unwrap();
        }
        println!("{label}: {:?} per frame", t0.elapsed() / 10);
    }
}

#[allow(dead_code)]
fn bench() {}
