//! # wordpop-core
//!
//! The strongly typed composition model of WordPop Studio.
//!
//! Every other subsystem (editor UI, persistence, animation, rasterization and
//! video export) speaks in terms of the types defined here. The crate is pure
//! data plus small, deterministic helpers: it performs no I/O.
//!
//! The same model drives the interactive preview and the final export, which is
//! what guarantees that what the user sees in the editor is what gets encoded.

pub mod animation;
pub mod asset_ref;
pub mod audio;
pub mod color;
pub mod component;
pub mod element;
pub mod geometry;
pub mod ids;
pub mod paint;
pub mod project;
pub mod scene;
pub mod template;
pub mod thumbnail;
pub mod time;
pub mod timeline;
pub mod timer;
pub mod transition;
pub mod typography;
pub mod validation;

pub use animation::{Animation, AnimationAnchor, AnimationKind, Direction, Easing};
pub use asset_ref::{AssetRef, AssetResolver, AssetRoots, AssetScope};
pub use audio::AudioClip;
pub use color::Color;
pub use component::ComponentDef;
pub use element::{Element, ElementKind, Fit, ImageCrop, ImageProps, ShapeKind, ShapeProps, TextProps, Timing, Transform};
pub use geometry::{Size, Vec2};
pub use ids::new_id;
pub use paint::{Fill, GradientStop, Shadow, Stroke};
pub use project::{Canvas, ExportSettings, Project, SplitRule, VideoEncoder, PROJECT_SCHEMA_VERSION};
pub use scene::{Background, BackgroundImage, Scene};
pub use template::{Template, Theme, TEMPLATE_FORMAT_VERSION};
pub use thumbnail::{THUMBNAIL_AT_MS, THUMBNAIL_HORIZONTAL, THUMBNAIL_VERTICAL, ThumbnailDesign, ThumbnailLink, ThumbnailTitle, TitleBox, TitleShadow};
pub use time::{FrameRate, Millis};
pub use timeline::{SceneSpan, Timeline};
pub use timer::{TimerPreset, TimerProps, TimerSounds, TimerStyle};
pub use transition::{Transition, TransitionKind};
pub use typography::{AutoFit, FontSpec, TextAlign, TextBackground, TextCase, TextStyle, VerticalAlign};
