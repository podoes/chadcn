//! A list of facts or settings as label and value rows.
//!
//! ## Use when
//! - Showing several properties of one object: image, port, restart policy, owner.
//!
//! ## Use instead
//! - Many objects with the same properties: use [`Table`](super::table::Table).
//! - One number that is the answer: use [`Stat`](super::stat::Stat).
//! - Values someone can change: use [`Input`](super::field::Input).
//!
//! ## Accessibility
//! - A description list: each label is read with its value.
//!
//! ## Examples
//! ```
//! use chadcn_components::key_value::KeyValue;
//! use maud::{Render, html};
//!
//! let facts = KeyValue::new()
//!     .row("Image", html! { "ghcr.io/chikof/api:9f3c2ab" })
//!     .row("Port", html! { "8080" });
//! assert!(facts.render().into_string().contains("<dt"));
//! ```
//! ```
//! use chadcn_components::{key_value::KeyValue, tag::Tag};
//! use maud::Render;
//!
//! let policy = KeyValue::new().row("Restart policy", Tag::new("on-failure").render());
//! assert!(policy.render().into_string().contains("cn-tag"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::{Markup, Render};

/// Label and value rows. Attributes go on the list.
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct KeyValue<'a> {
    rows: Vec<(&'a str, Markup)>,
    attrs: Attrs,
}

impl<'a> KeyValue<'a> {
    /// A list without rows.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a fact: its label and whatever shows the value.
    pub fn row(mut self, label: &'a str, value: Markup) -> Self {
        self.rows.push((label, value));
        self
    }
}

impl Attributes for KeyValue<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for KeyValue<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "dl")
            .attr("data-ui", "key-value")
            .finish(&["cn-kv"], &self.attrs);
        for (label, value) in &self.rows {
            out.push_str("<div class=\"cn-kv-row\"><dt class=\"cn-kv-label\">");
            label.render_to(out);
            out.push_str("</dt><dd class=\"cn-kv-value\">");
            value.render_to(out);
            out.push_str("</dd></div>");
        }
        out.push_str("</dl>");
    }
}
