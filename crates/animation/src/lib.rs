//! # wordpop-animation
//!
//! Pure functions that turn declarative [`wordpop_core::Animation`]s into the
//! visual state of an element at a given moment. There is no hidden state:
//! evaluating the same element at the same time always yields the same
//! result, which is what makes preview and export frame-identical.

pub mod easing;
pub mod evaluate;
pub mod transition;

pub use easing::ease;
pub use evaluate::{evaluate_element, ElementState, EvalMode, Reveal};
pub use transition::{transition_progress, TransitionFrame};
