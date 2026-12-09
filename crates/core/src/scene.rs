//! Scenes: the unit of sequencing in a project.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::asset_ref::AssetRef;
use crate::audio::AudioClip;
use crate::color::Color;
use crate::element::{Element, Fit};
use crate::paint::Fill;
use crate::time::Millis;
use crate::transition::Transition;

/// Optional photo/texture drawn over the background fill.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BackgroundImage {
    pub source: AssetRef,
    pub fit: Fit,
    pub opacity: f32,
    /// Gaussian-like blur radius in pixels (0 = sharp).
    pub blur: f32,
}

/// The bottom-most layer of every scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Background {
    pub fill: Fill,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image: Option<BackgroundImage>,
}

impl Background {
    #[must_use]
    pub const fn solid(color: Color) -> Self {
        Self { fill: Fill::Solid { color }, image: None }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub duration_ms: Millis,
    pub background: Background,
    /// Layers in z-order (first = bottom).
    pub elements: Vec<Element>,
    #[serde(default)]
    pub audio: Vec<AudioClip>,
    /// Transition from the previous scene into this one.
    #[serde(default)]
    pub transition_in: Transition,
    /// Groups scenes generated from the same data row (e.g. the question and
    /// answer scenes of one vocabulary word). Used for batch splitting and
    /// template re-application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub item_key: Option<String>,
    /// Data values substituted into `{{field}}` tokens and image bindings.
    #[serde(default)]
    pub data: BTreeMap<String, String>,
}

impl Scene {
    #[must_use]
    pub fn new(name: impl Into<String>, duration_ms: Millis, background: Background) -> Self {
        Self {
            id: crate::ids::new_id(),
            name: name.into(),
            duration_ms,
            background,
            elements: Vec::new(),
            audio: Vec::new(),
            transition_in: Transition::CUT,
            item_key: None,
            data: BTreeMap::new(),
        }
    }

    /// Looks up an element by id.
    #[must_use]
    pub fn element(&self, id: &str) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }

    /// Replaces `{{field}}` tokens in `text` with this scene's data values.
    /// Unknown tokens are left untouched so the user can spot them.
    #[must_use]
    pub fn substitute(&self, text: &str) -> String {
        substitute_tokens(text, &self.data)
    }
}

/// Replaces `{{key}}` tokens using `data`. Whitespace inside braces is ignored.
#[must_use]
pub fn substitute_tokens(text: &str, data: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        match after.find("}}") {
            Some(close) => {
                let key = after[..close].trim();
                match data.get(key) {
                    Some(value) => out.push_str(value),
                    None => out.push_str(&rest[open..open + 2 + close + 2]),
                }
                rest = &after[close + 2..];
            }
            None => {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_known_tokens_only() {
        let data = BTreeMap::from([("word".to_owned(), "Pencil".to_owned())]);
        assert_eq!(substitute_tokens("{{ word }}!", &data), "Pencil!");
        assert_eq!(substitute_tokens("{{missing}} x", &data), "{{missing}} x");
        assert_eq!(substitute_tokens("open {{word", &data), "open {{word");
        assert_eq!(substitute_tokens("/ˈpensəl/", &data), "/ˈpensəl/");
    }
}
