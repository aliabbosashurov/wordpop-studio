//! Decoded-image cache with resolution buckets.
//!
//! Large photographs are decoded once and downscaled (high-quality filter) to
//! the smallest power-of-two bucket that covers the on-screen size. Preview
//! frames therefore never touch full-resolution pixels, while export uses the
//! original resolution when needed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use image::imageops::FilterType;
use image::{DynamicImage, RgbaImage};
use tiny_skia::{IntSize, Pixmap};

use crate::blur::blur;

/// A decoded image at some bucket resolution.
pub struct CachedImage {
    pub pixmap: Pixmap,
    /// Dimensions of the original file.
    pub original_width: u32,
    pub original_height: u32,
}

#[derive(Hash, PartialEq, Eq, Clone)]
struct Key {
    path: PathBuf,
    modified: Option<SystemTime>,
    bucket: u32,
    blur_tenths: u32,
}

/// Memory budget for cached pixels before the cache is flushed.
const BUDGET_BYTES: usize = 768 * 1024 * 1024;

#[derive(Default)]
pub struct ImageCache {
    originals: HashMap<(PathBuf, Option<SystemTime>), Arc<RgbaImage>>,
    scaled: HashMap<Key, Arc<CachedImage>>,
    bytes: usize,
}

fn bucket_for(needed_edge: f32, original_edge: u32) -> u32 {
    let needed = needed_edge.ceil().max(64.0) as u32;
    needed.next_power_of_two().min(original_edge.max(1))
}

fn to_pixmap(img: &RgbaImage) -> Option<Pixmap> {
    let size = IntSize::from_wh(img.width(), img.height())?;
    let mut data = img.as_raw().clone();
    for px in data.as_chunks_mut::<4>().0 {
        let a = u16::from(px[3]);
        if a < 255 {
            for c in &mut px[..3] {
                *c = ((u16::from(*c) * a + 127) / 255) as u8;
            }
        }
    }
    Pixmap::from_vec(data, size)
}

impl ImageCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops every cached image.
    pub fn clear(&mut self) {
        self.originals.clear();
        self.scaled.clear();
        self.bytes = 0;
    }

    fn original(&mut self, path: &Path, modified: Option<SystemTime>) -> Result<Arc<RgbaImage>, String> {
        let key = (path.to_path_buf(), modified);
        if let Some(img) = self.originals.get(&key) {
            return Ok(Arc::clone(img));
        }
        let decoded: DynamicImage = image::ImageReader::open(path)
            .map_err(|e| e.to_string())?
            .with_guessed_format()
            .map_err(|e| e.to_string())?
            .decode()
            .map_err(|e| e.to_string())?;
        let rgba = Arc::new(decoded.into_rgba8());
        self.bytes += rgba.as_raw().len();
        self.originals.insert(key, Arc::clone(&rgba));
        Ok(rgba)
    }

    /// Returns `path` decoded at a resolution suitable for drawing it with its
    /// longest edge at `needed_edge` device pixels, optionally blurred by
    /// `blur_radius` (expressed in *original* image pixels).
    pub fn get(&mut self, path: &Path, needed_edge: f32, blur_radius: f32) -> Result<Arc<CachedImage>, String> {
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if self.bytes > BUDGET_BYTES {
            self.clear();
        }
        let original = self.original(path, modified)?;
        let (ow, oh) = original.dimensions();
        let bucket = bucket_for(needed_edge, ow.max(oh));
        let key = Key {
            path: path.to_path_buf(),
            modified,
            bucket,
            blur_tenths: (blur_radius.max(0.0) * 10.0).round() as u32,
        };
        if let Some(hit) = self.scaled.get(&key) {
            return Ok(Arc::clone(hit));
        }
        let scaled = if bucket >= ow.max(oh) {
            (*original).clone()
        } else {
            let factor = bucket as f32 / ow.max(oh) as f32;
            let (w, h) = (((ow as f32 * factor).round() as u32).max(1), ((oh as f32 * factor).round() as u32).max(1));
            image::imageops::resize(&*original, w, h, FilterType::CatmullRom)
        };
        let mut pixmap = to_pixmap(&scaled).ok_or_else(|| "image has zero size".to_owned())?;
        if blur_radius > 0.0 {
            let factor = pixmap.width() as f32 / ow as f32;
            blur(&mut pixmap, blur_radius * factor);
        }
        self.bytes += pixmap.data().len();
        let entry = Arc::new(CachedImage { pixmap, original_width: ow, original_height: oh });
        self.scaled.insert(key, Arc::clone(&entry));
        Ok(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_are_powers_of_two_capped_by_original() {
        assert_eq!(bucket_for(300.0, 4000), 512);
        assert_eq!(bucket_for(3000.0, 2000), 2000);
        assert_eq!(bucket_for(10.0, 4000), 64);
    }
}
