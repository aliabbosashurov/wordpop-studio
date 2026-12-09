//! End-to-end rasterization tests using the bundled fonts.

use std::path::PathBuf;
use std::sync::Arc;

use wordpop_animation::EvalMode;
use wordpop_core::*;
use wordpop_graphics::{FontLibrary, RenderOptions, Renderer};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn renderer(project_dir: Option<PathBuf>) -> Renderer {
    let mut fonts = FontLibrary::empty();
    for entry in walk(&repo_root().join("assets/fonts")) {
        if entry.extension().is_some_and(|e| e == "ttf" || e == "otf") {
            fonts.load_file(&entry).expect("font loads");
        }
    }
    let roots = AssetRoots { project: project_dir, ..AssetRoots::default() };
    Renderer::new(fonts, Arc::new(roots))
}

fn walk(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { out.extend(walk(&p)) } else { out.push(p) }
    }
    out
}

fn text(content: &str, family: &str, weight: u16, size: f32, color: Color, t: Transform) -> Element {
    Element::new(
        content,
        t,
        ElementKind::Text(TextProps {
            content: content.to_owned(),
            style: TextStyle {
                font: FontSpec::new(family, weight),
                size,
                color,
                align: TextAlign::Center,
                vertical_align: VerticalAlign::Middle,
                letter_spacing: 0.0,
                line_height: 1.2,
                case: TextCase::None,
                outline: None,
                shadow: Some(Shadow { color: Color::rgba(0, 0, 0, 60), offset: Vec2::new(0.0, 6.0), blur: 12.0 }),
            },
            background: None,
            auto_fit: AutoFit::default(),
        }),
    )
}

fn sample_scene(image: Option<AssetRef>) -> Scene {
    let navy = Color::hex(0x1B2A4A);
    let mut scene = Scene::new("Question", 3000, Background::solid(Color::hex(0xFAF6EE)));
    scene.elements.push(Element::rectangle("Card", Transform::rect(90.0, 520.0, 900.0, 900.0), Fill::solid(Color::WHITE), 48.0));
    if let Some(src) = image {
        scene.elements.push(Element::new(
            "Photo",
            Transform::rect(140.0, 570.0, 800.0, 800.0),
            ElementKind::Image(ImageProps {
                source: Some(src),
                original: None,
                binding: None,
                fit: Fit::Cover,
                crop: ImageCrop::FULL,
                corner_radius: 32.0,
                border: Some(wordpop_core::Stroke { color: Color::hex(0xF4C430), width: 8.0 }),
                shadow: None,
            }),
        ));
    }
    scene.elements.push(text("What is this called?", "Poppins", 800, 92.0, navy, Transform::rect(80.0, 200.0, 920.0, 260.0)));
    scene.elements.push(text("/ˈpensəl/ — θ ð ʃ ʒ ŋ ɪ ʊ æ", "Inter", 500, 64.0, Color::hex(0x149C94), Transform::rect(80.0, 1450.0, 920.0, 120.0)));
    scene.elements.push(Element::new(
        "Timer",
        Transform::rect(415.0, 1620.0, 250.0, 250.0),
        ElementKind::Timer(TimerProps {
            preset: TimerPreset::ProgressRing,
            countdown_ms: 3000,
            style: TimerStyle {
                primary: Color::hex(0x149C94),
                track: Color::hex(0xE4E0D6),
                text_color: navy,
                background: Some(Fill::solid(Color::WHITE)),
                thickness: 22.0,
                font: FontSpec::new("Poppins", 700),
                font_scale: 0.42,
                show_number: true,
                segments: 12,
            },
            sounds: TimerSounds::default(),
        }),
    ));
    scene
}

fn write_sample_image(dir: &std::path::Path) -> AssetRef {
    let img = image::RgbaImage::from_fn(1200, 900, |x, y| {
        image::Rgba([(x * 255 / 1200) as u8, (y * 255 / 900) as u8, 180, 255])
    });
    img.save(dir.join("photo.png")).unwrap();
    AssetRef::project("photo.png")
}

fn pixel(frame: &wordpop_graphics::Frame, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * frame.width() + x) * 4) as usize;
    frame.rgba()[i..i + 4].try_into().unwrap()
}

#[test]
fn renders_question_scene_with_fonts_images_and_timer() {
    let dir = tempfile::tempdir().unwrap();
    let image = write_sample_image(dir.path());
    let mut r = renderer(Some(dir.path().to_path_buf()));
    let scene = sample_scene(Some(image));
    let frame = r.render_scene(&Canvas::VERTICAL_HD, &scene, 1500.0, RenderOptions::export()).unwrap();

    assert_eq!((frame.width(), frame.height()), (1080, 1920));
    assert!(frame.diagnostics.is_clean(), "{:?}", frame.diagnostics);
    assert_eq!(pixel(&frame, 5, 5), [0xFA, 0xF6, 0xEE, 0xFF], "background color");
    // Photo center: blue-ish gradient pixel, not card white.
    let photo = pixel(&frame, 540, 970);
    assert!(photo[2] > 150 && photo[0] < 200, "photo drawn: {photo:?}");
    // Title row contains dark navy glyph pixels.
    let dark = (200..460).flat_map(|y| (80..1000).map(move |x| (x, y))).filter(|&(x, y)| pixel(&frame, x, y)[0] < 80).count();
    assert!(dark > 5_000, "title glyphs drawn ({dark} dark px)");

    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/output");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("graphics-question.png"), frame.encode_png().unwrap()).unwrap();
}

#[test]
fn rendering_is_deterministic() {
    let mut r = renderer(None);
    let scene = sample_scene(None);
    let a = r.render_scene(&Canvas::VERTICAL_HD, &scene, 700.0, RenderOptions::export()).unwrap();
    let b = r.render_scene(&Canvas::VERTICAL_HD, &scene, 700.0, RenderOptions::export()).unwrap();
    assert!(a.rgba() == b.rgba());
}

#[test]
fn preview_scale_produces_smaller_frame_and_reports_missing_assets() {
    let mut r = renderer(None);
    let scene = sample_scene(Some(AssetRef::project("does-not-exist.png")));
    let f = r.render_scene(&Canvas::VERTICAL_HD, &scene, 0.0, RenderOptions::preview(0.5, EvalMode::Settled)).unwrap();
    assert_eq!((f.width(), f.height()), (540, 960));
    assert_eq!(f.diagnostics.missing_assets.len(), 1);
}

#[test]
fn missing_fonts_are_reported_not_fatal() {
    let mut r = renderer(None);
    let mut scene = Scene::new("s", 1000, Background::solid(Color::WHITE));
    scene.elements.push(text("Hi", "No Such Family", 400, 40.0, Color::BLACK, Transform::rect(0.0, 0.0, 300.0, 100.0)));
    let f = r.render_scene(&Canvas::VERTICAL_HD, &scene, 0.0, RenderOptions::export()).unwrap();
    assert!(f.diagnostics.missing_fonts.contains("No Such Family"));
}

#[test]
fn crossfade_blends_previous_scene() {
    let mut r = renderer(None);
    let a = Scene::new("a", 1000, Background::solid(Color::BLACK));
    let mut b = Scene::new("b", 1000, Background::solid(Color::WHITE));
    b.transition_in = Transition { kind: TransitionKind::Crossfade, duration_ms: 400, easing: Easing::Linear };
    let canvas = Canvas { width: 64, height: 64, fps: FrameRate::FPS_30 };
    let mid = r.render_frame(&canvas, Some(&a), &b, 200.0, RenderOptions::export()).unwrap();
    let v = pixel(&mid, 10, 10)[0];
    assert!((120..=135).contains(&v), "half blend, got {v}");
    let end = r.render_frame(&canvas, Some(&a), &b, 400.0, RenderOptions::export()).unwrap();
    assert_eq!(pixel(&end, 10, 10)[0], 255);
}
