//! The part of chadcn an application does not copy: the attribute type every component
//! forwards, the class name check, and a few helpers that must not fork.
//!
//! ```
//! use chadcn::{Attrs, Tag};
//! use maud::Render;
//!
//! let mut extra = Attrs::default();
//! extra.set("data-on:click", "@post('/deploy')");
//! let mut html = String::new();
//! Tag::open(&mut html, "button").attr("type", "button").finish(&["cn-button"], &extra);
//! "Deploy <now>".render_to(&mut html);
//! html.push_str("</button>");
//! assert!(html.starts_with(r#"<button type="button" class="cn-button" data-on:click="#));
//! assert!(html.contains("Deploy &lt;now&gt;"));
//! ```

mod attrs;
mod bundle;
pub mod check;
mod icon;
mod id;
mod label;
mod tag;
mod text;

pub use attrs::{Attributes, Attrs};
pub use bundle::{Bundle, Part};
pub use icon::Icon;
pub use id::Id;
pub use label::Label;
pub use tag::Tag;
pub use text::{fingerprint, js_string};
