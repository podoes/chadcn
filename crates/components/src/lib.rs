//! The chadcn component registry: the canonical sources `chadcn add` copies into an app.
//!
//! Every component is one `.rs` file plus its own `.css` and, when it needs one, `.js`.
//! The module documentation of each file is its machine-readable description.
#![allow(
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    reason = "an app owns its copy of these types, so there is no semver boundary to protect"
)]

pub mod badge;
pub mod button;
pub mod card;
pub mod choice;
pub mod dialog;
pub mod empty_state;
pub mod field;
pub mod icon;
pub mod menu;
pub mod table;
pub mod tabs;
pub mod toast;
pub mod tooltip;

/// Compiles and runs the Rust examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/architecture.md")]
struct Guide;
