//! The chadcn catalog and what can be done with it. The `chadcn` command is a thin shell
//! over this crate; other tools (a linter, a server for agents) use it the same way.
//!
//! - [`catalog`] is the registry: every component's files, dependencies and content hash.
//! - [`describe`] turns a component's source into a [`Description`].
//! - [`App`] ejects components into an application, compares and updates them.
//! - [`check`] finds mistakes in an application's sources.
//! - [`look`] opens a page or a snippet in a headless browser and reports what is wrong.
//! - [`docs`] is the short text about components.
//! - [`search`] finds the component for a need.
//! - [`find()`] says in which file and line that component is.
//! - [`mcp`] offers all of it to an agent over the Model Context Protocol.
//!
//! ```
//! let button = chadcn_registry::describe("button")?;
//! assert!(button.types.iter().any(|t| t.name == "IconButton"));
//! # Ok::<(), chadcn_registry::Error>(())
//! ```

pub mod catalog;
pub mod check;
mod description;
pub mod docs;
mod error;
mod find;
mod install;
pub mod look;
pub mod mcp;
pub mod search;

pub use description::{
    Constructor, Description, Parameter, Property, Type, Variant, Variants, describe, describe_all,
};
pub use error::Error;
pub use find::{Hit, find};
pub use install::{App, Change, ChangeKind, Ejected, Init};
