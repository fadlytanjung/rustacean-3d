//! Bevy scenes for the lessons, drawn with the scene vocabulary (docs/05 §10).
//! Spec 001 spike: the ownership move scene (ADR-003).

pub mod ownership;
#[cfg(target_arch = "wasm32")]
mod web;

pub use ownership::OwnershipMovePlugin;
