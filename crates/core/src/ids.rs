//! Identifier helpers.
//!
//! Identifiers are opaque strings (UUID v4 by default). Using plain strings
//! keeps the JSON format readable and lets the frontend mint identifiers for
//! optimistic edits without a round trip.

/// Creates a new random identifier.
#[must_use]
pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
