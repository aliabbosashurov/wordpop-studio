//! Reusable templates.
//!
//! A template is a recipe for a project: canvas, theme and three groups of
//! scene blueprints. When a project is created from data rows, `intro` scenes
//! are emitted once, `item` scenes once per row (with the row's values in
//! [`crate::Scene::data`]) and `outro` scenes once at the end.
//!
//! The on-disk format is documented in `docs/TEMPLATE_FORMAT.md`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::audio::AudioClip;
use crate::color::Color;
use crate::project::Canvas;
use crate::scene::Scene;
use crate::thumbnail::ThumbnailDesign;
use crate::typography::FontSpec;

/// Current template file format version.
pub const TEMPLATE_FORMAT_VERSION: u32 = 1;

/// Named colors and fonts that describe a template's look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Theme {
    pub background: Color,
    pub text: Color,
    pub accent: Color,
    pub secondary: Color,
    pub heading_font: FontSpec,
    pub body_font: FontSpec,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Template {
    pub format_version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    /// Built-in templates are read-only; duplicate them to customize.
    #[serde(default)]
    pub builtin: bool,
    pub canvas: Canvas,
    pub theme: Theme,
    #[serde(default)]
    pub intro: Vec<Scene>,
    pub item: Vec<Scene>,
    #[serde(default)]
    pub outro: Vec<Scene>,
    #[serde(default)]
    pub music: Vec<AudioClip>,
    /// Example values used for previews and for new single-item projects.
    #[serde(default)]
    pub sample: BTreeMap<String, String>,
    /// The cover image of videos made with this template. `None` until the design has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub thumbnail: Option<ThumbnailDesign>,
}
