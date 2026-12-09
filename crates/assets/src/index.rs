//! The persisted asset index (metadata cache).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::{AssetRef, AssetScope, Fill};

use crate::kind::AssetKind;
use crate::{AssetError, Result};

/// Version of the `asset-index.json` cache format.
pub const INDEX_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FontFaceInfo {
    pub family: String,
    /// Sub-family / style name as stored in the font (e.g. "Bold Italic").
    pub style_name: String,
    pub weight: u16,
    pub italic: bool,
    pub variable: bool,
    /// Weight range for variable fonts with a `wght` axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub weight_range: Option<(u16, u16)>,
}

/// Kind-specific metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AssetMeta {
    Font { faces: Vec<FontFaceInfo> },
    Image { width: u32, height: u32 },
    Audio {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        duration_ms: Option<u32>,
    },
    /// A JSON background preset (solid color or gradient).
    FillPreset { fill: Fill },
    /// A template or component definition file.
    Document { name: String },
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AssetStatus {
    Ok,
    /// The file is in the library but could not be read or parsed.
    Invalid { reason: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AssetEntry {
    /// Stable identifier; survives renames detected by content hash.
    pub id: String,
    pub kind: AssetKind,
    /// Lower-case sub-folder (e.g. `heading`, `answer-reveal`); empty if none.
    pub category: String,
    pub scope: AssetScope,
    /// `/`-separated path relative to the library root.
    pub path: String,
    pub file_name: String,
    /// Human-friendly name, disambiguated when file names collide.
    pub display_name: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// Modification time, milliseconds since the Unix epoch.
    #[ts(type = "number")]
    pub modified_ms: u64,
    /// BLAKE3 content hash (hex).
    pub hash: String,
    pub status: AssetStatus,
    pub meta: AssetMeta,
    /// Absolute path of the generated thumbnail, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub thumbnail: Option<String>,
    /// Id of an earlier entry with identical content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub duplicate_of: Option<String>,
}

impl AssetEntry {
    /// Reference to this asset for use in documents.
    #[must_use]
    pub fn asset_ref(&self) -> AssetRef {
        AssetRef { scope: self.scope, path: self.path.clone(), content_hash: Some(self.hash.clone()) }
    }
}

/// All entries of one library root, keyed by relative path.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndex {
    pub version: u32,
    pub entries: BTreeMap<String, AssetEntry>,
}

impl AssetIndex {
    /// Loads an index file; a missing, outdated or corrupt file yields an
    /// empty index (the scanner will rebuild it).
    #[must_use]
    pub fn load_or_default(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|idx| idx.version == INDEX_VERSION)
            .unwrap_or_else(|| Self { version: INDEX_VERSION, entries: BTreeMap::new() })
    }

    /// Writes the index atomically (temp file + rename).
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AssetError::io(parent, e))?;
        }
        let json = serde_json::to_vec(self).map_err(|e| AssetError::Index(e.to_string()))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| AssetError::io(&tmp, e))?;
        std::fs::rename(&tmp, path).map_err(|e| AssetError::io(path, e))
    }

    /// Finds an entry by content hash (used to relocate renamed files).
    #[must_use]
    pub fn find_by_hash(&self, hash: &str) -> Option<&AssetEntry> {
        self.entries.values().find(|e| e.hash == hash)
    }
}
