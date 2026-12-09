//! Metadata extraction for individual files.

use std::path::Path;

use wordpop_core::Fill;

use crate::index::{AssetMeta, FontFaceInfo};
use crate::kind::AssetKind;

/// Probes audio duration. Implemented by the media layer (FFprobe) so this
/// crate stays free of process-spawning code.
pub trait AudioProbe: Send + Sync {
    fn duration_ms(&self, path: &Path) -> Option<u32>;
}

const NAME_FAMILY: u16 = 1;
const NAME_SUBFAMILY: u16 = 2;
const NAME_TYPOGRAPHIC_FAMILY: u16 = 16;
const NAME_TYPOGRAPHIC_SUBFAMILY: u16 = 17;

fn name(face: &ttf_parser::Face, id: u16) -> Option<String> {
    face.names().into_iter().filter(|n| n.name_id == id).find_map(|n| n.to_string()).filter(|s| !s.trim().is_empty())
}

/// Reads every face in a font file (collections contain several).
pub fn font_faces(data: &[u8]) -> Result<Vec<FontFaceInfo>, String> {
    let count = ttf_parser::fonts_in_collection(data).unwrap_or(1);
    let mut faces = Vec::new();
    for index in 0..count {
        let face = ttf_parser::Face::parse(data, index).map_err(|e| e.to_string())?;
        let family = name(&face, NAME_TYPOGRAPHIC_FAMILY)
            .or_else(|| name(&face, NAME_FAMILY))
            .ok_or_else(|| "font has no family name".to_owned())?;
        let style_name = name(&face, NAME_TYPOGRAPHIC_SUBFAMILY).or_else(|| name(&face, NAME_SUBFAMILY)).unwrap_or_default();
        let weight_range = face
            .variation_axes()
            .into_iter()
            .find(|a| a.tag == ttf_parser::Tag::from_bytes(b"wght"))
            .map(|a| (a.min_value.round() as u16, a.max_value.round() as u16));
        faces.push(FontFaceInfo {
            family,
            style_name,
            weight: face.weight().to_number(),
            italic: face.is_italic(),
            variable: face.is_variable(),
            weight_range,
        });
    }
    Ok(faces)
}

/// Extracts metadata for `path` of the given kind.
pub fn extract(kind: AssetKind, path: &Path, data: &[u8], audio: Option<&dyn AudioProbe>) -> Result<AssetMeta, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    match kind {
        AssetKind::Font => font_faces(data).map(|faces| AssetMeta::Font { faces }),
        AssetKind::Background if ext == "json" => serde_json::from_slice::<Fill>(data)
            .map(|fill| AssetMeta::FillPreset { fill })
            .map_err(|e| format!("not a valid fill preset: {e}")),
        AssetKind::Background | AssetKind::Image | AssetKind::Icon => {
            if ext == "svg" {
                return Ok(AssetMeta::None);
            }
            let reader = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().map_err(|e| e.to_string())?;
            let (width, height) = reader.into_dimensions().map_err(|e| e.to_string())?;
            Ok(AssetMeta::Image { width, height })
        }
        AssetKind::Sound | AssetKind::Music => Ok(AssetMeta::Audio { duration_ms: audio.and_then(|p| p.duration_ms(path)) }),
        AssetKind::Template | AssetKind::Component => {
            let value: serde_json::Value = serde_json::from_slice(data).map_err(|e| format!("invalid JSON: {e}"))?;
            let name = value.get("name").and_then(|n| n.as_str()).ok_or_else(|| "missing `name` field".to_owned())?;
            Ok(AssetMeta::Document { name: name.to_owned() })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundled(rel: &str) -> Vec<u8> {
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts").join(rel)).unwrap()
    }

    #[test]
    fn reads_static_font_metadata() {
        let faces = font_faces(&bundled("heading/Poppins-Bold.ttf")).unwrap();
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0].family, "Poppins");
        assert_eq!(faces[0].weight, 700);
        assert!(!faces[0].variable);
    }

    #[test]
    fn reads_variable_font_axes() {
        let faces = font_faces(&bundled("body/Inter[opsz,wght].ttf")).unwrap();
        assert_eq!(faces[0].family, "Inter");
        assert!(faces[0].variable);
        assert_eq!(faces[0].weight_range, Some((100, 900)));
    }

    #[test]
    fn rejects_garbage_fonts() {
        assert!(font_faces(b"definitely not a font").is_err());
    }
}
