//! Reusable components: named groups of elements that can be inserted into
//! any scene (timers, answer panels, badges...).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::element::Element;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ComponentCategory {
    Timer,
    Label,
    Panel,
    Decoration,
    Progress,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ComponentDef {
    pub id: String,
    pub name: String,
    pub category: ComponentCategory,
    #[serde(default)]
    pub builtin: bool,
    /// Elements positioned in canvas coordinates. Inserting a component
    /// re-generates element ids.
    pub elements: Vec<Element>,
}
