//! Thumbnail generation for the asset browser.

use std::path::Path;
use std::sync::Arc;

use image::imageops::FilterType;
use wordpop_core::{
    AssetRoots, AutoFit, Background, Canvas, Color, Element, ElementKind, FontSpec, FrameRate, Scene, TextAlign, TextCase,
    TextProps, TextStyle, Transform, VerticalAlign,
};
use wordpop_graphics::{FontLibrary, RenderOptions, Renderer};

/// Longest edge of image thumbnails in pixels (covers 2× Retina tiles).
pub const THUMBNAIL_EDGE: u32 = 360;

/// Writes a downscaled PNG thumbnail of the image at `src` to `dst`.
pub fn image_thumbnail(src: &Path, dst: &Path) -> Result<(), String> {
    let img = image::ImageReader::open(src)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;
    let thumb = img.resize(THUMBNAIL_EDGE, THUMBNAIL_EDGE, FilterType::Triangle);
    write_png(&thumb.into_rgba8(), dst)
}

fn write_png(img: &image::RgbaImage, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = dst.with_extension("png.tmp");
    img.save_with_format(&tmp, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dst).map_err(|e| e.to_string())
}

/// Renders a specimen ("Aa Bb 123") of the font file at `src` to `dst`
/// using the same rasterizer as the video renderer.
pub fn font_thumbnail(src: &Path, family: &str, weight: u16, italic: bool, dst: &Path) -> Result<(), String> {
    let mut fonts = FontLibrary::empty();
    fonts.load_file(src).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(fonts, Arc::new(AssetRoots::default()));
    let canvas = Canvas { width: 480, height: 160, fps: FrameRate::FPS_30 };
    let mut scene = Scene::new("specimen", 1000, Background::solid(Color::WHITE));
    scene.elements.push(Element::new(
        "specimen",
        Transform::rect(16.0, 8.0, 448.0, 144.0),
        ElementKind::Text(TextProps {
            content: "Aa Bb Qq 123".to_owned(),
            style: TextStyle {
                font: FontSpec { family: family.to_owned(), weight, italic },
                size: 64.0,
                color: Color::hex(0x1B2A4A),
                align: TextAlign::Left,
                vertical_align: VerticalAlign::Middle,
                letter_spacing: 0.0,
                line_height: 1.1,
                case: TextCase::None,
                outline: None,
                shadow: None,
            },
            background: None,
            auto_fit: AutoFit { enabled: true, min_size: 12.0 },
        }),
    ));
    let frame = renderer.render_scene(&canvas, &scene, 0.0, RenderOptions::export()).map_err(|e| e.to_string())?;
    let img = image::RgbaImage::from_raw(frame.width(), frame.height(), frame.rgba().to_vec())
        .ok_or_else(|| "invalid frame buffer".to_owned())?;
    write_png(&img, dst)
}
