//! Audio clips placed on the timeline.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::asset_ref::AssetRef;
use crate::time::Millis;

/// A sound placed on the timeline.
///
/// For scene audio, `start_ms` is relative to the scene start; for project
/// music it is relative to the start of the video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AudioClip {
    pub id: String,
    pub name: String,
    pub source: AssetRef,
    pub start_ms: Millis,
    /// Playback length. `None` plays to the end of the file (or of the
    /// containing scene/video when looping).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub duration_ms: Option<Millis>,
    /// Offset into the source file where playback begins.
    pub trim_start_ms: Millis,
    /// Linear gain, 1.0 = unchanged.
    pub volume: f32,
    pub fade_in_ms: Millis,
    pub fade_out_ms: Millis,
    #[serde(rename = "loop")]
    #[ts(rename = "loop")]
    pub looped: bool,
    pub muted: bool,
}

impl AudioClip {
    #[must_use]
    pub fn new(name: impl Into<String>, source: AssetRef, start_ms: Millis) -> Self {
        Self {
            id: crate::ids::new_id(),
            name: name.into(),
            source,
            start_ms,
            duration_ms: None,
            trim_start_ms: 0,
            volume: 1.0,
            fade_in_ms: 0,
            fade_out_ms: 0,
            looped: false,
            muted: false,
        }
    }
}
