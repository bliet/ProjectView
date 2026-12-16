//! Dioxus desktop UI of projectView.
//!
//! Components call use cases only. Logic lives in the [`view`] module, which
//! has no Dioxus types, so it can be tested without rendering.

mod components;
mod launch;
pub mod view;

pub use launch::{Services, launch};
