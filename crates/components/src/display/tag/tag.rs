//! A small outlined label for a fact that is not a status.
//!
//! ## Use when
//! - Naming a property of something: its runtime, region, architecture or a role.
//!
//! ## Use instead
//! - The state of something, running or failed: use [`Badge`](super::badge::Badge).
//! - Something that can be pressed: use [`Button`](super::button::Button).
//!
//! ## Accessibility
//! - Plain text; the outline carries no meaning.
//!
//! ## Examples
//! ```
//! use chadcn_components::tag::Tag;
//! use maud::Render;
//!
//! assert!(Tag::new("rootless").render().into_string().contains("rootless"));
//! ```
//! ```
//! use chadcn::Attributes;
//! use chadcn_components::tag::Tag;
//! use maud::Render;
//!
//! let region = Tag::new("eu-west").attr("title", "Region");
//! assert!(region.render().into_string().contains("title=\"Region\""));
//! ```

use chadcn::{Attributes, Attrs, Tag as Element};
use maud::Render;

/// A label. Attributes go on it.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Tag<'a> {
    text: &'a str,
    attrs: Attrs,
}

impl<'a> Tag<'a> {
    /// A label reading `text`.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            attrs: Attrs::default(),
        }
    }
}

impl Attributes for Tag<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Tag<'_> {
    fn render_to(&self, out: &mut String) {
        Element::open(out, "span")
            .attr("data-ui", "tag")
            .finish(&["cn-tag"], &self.attrs);
        self.text.render_to(out);
        out.push_str("</span>");
    }
}
