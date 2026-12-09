//! Asset classification by folder and extension.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AssetKind {
    Font,
    Background,
    Image,
    Sound,
    Music,
    Icon,
    Template,
    Component,
}

pub const FONT_EXTENSIONS: &[&str] = &["ttf", "otf", "ttc", "otc"];
pub const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "tif", "tiff"];
pub const AUDIO_EXTENSIONS: &[&str] = &["wav", "mp3", "aac", "m4a", "flac", "aif", "aiff"];
/// Backgrounds may also be JSON files holding a [`wordpop_core::Fill`].
pub const FILL_PRESET_EXTENSION: &str = "json";

fn ext_in(ext: &str, list: &[&str]) -> bool {
    list.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

impl AssetKind {
    /// Kind associated with a top-level library folder (case-insensitive).
    #[must_use]
    pub fn from_folder(folder: &str) -> Option<Self> {
        Some(match folder.to_ascii_lowercase().as_str() {
            "fonts" => Self::Font,
            "backgrounds" => Self::Background,
            "images" => Self::Image,
            "sounds" => Self::Sound,
            "music" => Self::Music,
            "icons" => Self::Icon,
            "templates" => Self::Template,
            "components" => Self::Component,
            _ => return None,
        })
    }

    /// Whether a file with extension `ext` belongs in a folder of this kind.
    #[must_use]
    pub fn accepts_extension(self, ext: &str) -> bool {
        match self {
            Self::Font => ext_in(ext, FONT_EXTENSIONS),
            Self::Background => ext_in(ext, IMAGE_EXTENSIONS) || ext.eq_ignore_ascii_case(FILL_PRESET_EXTENSION),
            Self::Image => ext_in(ext, IMAGE_EXTENSIONS),
            Self::Icon => ext_in(ext, IMAGE_EXTENSIONS) || ext.eq_ignore_ascii_case("svg"),
            Self::Sound | Self::Music => ext_in(ext, AUDIO_EXTENSIONS),
            Self::Template | Self::Component => ext.eq_ignore_ascii_case("json"),
        }
    }

    /// Whether thumbnails are generated for this kind.
    #[must_use]
    pub const fn has_thumbnail(self) -> bool {
        matches!(self, Self::Font | Self::Background | Self::Image | Self::Icon)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_folders_and_extensions() {
        assert_eq!(AssetKind::from_folder("Fonts"), Some(AssetKind::Font));
        assert_eq!(AssetKind::from_folder("misc"), None);
        assert!(AssetKind::Font.accepts_extension("OTF"));
        assert!(!AssetKind::Font.accepts_extension("png"));
        assert!(AssetKind::Background.accepts_extension("json"));
        assert!(AssetKind::Sound.accepts_extension("m4a"));
    }
}
