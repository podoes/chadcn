//! The chadcn component registry: maud components with their styles and scripts.
//!
//! An app uses them from this crate, and copies one with `chadcn eject` to change it. Each
//! is a folder `src/<group>/<name>/`; `build.rs` finds them. The module documentation of
//! each is its machine-readable description.
#![allow(
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    reason = "an app owns its copy of these types, so there is no semver boundary to protect"
)]

mod all;

pub use all::*;

/// The `warm` theme: tokens only, to serve before [`PARTS`].
pub const WARM: &str = include_str!("../themes/warm.css");

/// The `neutral` theme, the default.
pub const NEUTRAL: &str = include_str!("../themes/neutral.css");

/// The files of one component, for tools: the registry and the gallery.
#[derive(Debug, Clone, Copy)]
pub struct Source {
    /// The module name.
    pub name: &'static str,
    /// Its folder under `src`, with a trailing `/`.
    pub dir: &'static str,
    /// The Rust source.
    pub rust: &'static str,
    /// The stylesheet, or empty.
    pub css: &'static str,
    /// The script, or empty.
    pub js: &'static str,
    /// The gallery states, or empty.
    pub examples: &'static str,
}

/// Compiles and runs the Rust examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/architecture.md")]
struct Guide;
