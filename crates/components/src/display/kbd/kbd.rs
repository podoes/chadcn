//! A keyboard key hint in the monospace face.
//!
//! ## Use when
//! - Telling someone which keys to press: a keyboard shortcut next to what it does.
//!
//! ## Use instead
//! - A command to type or copy: use [`CodeBlock`](super::code_block::CodeBlock).
//! - A label for a property: use [`Tag`](super::tag::Tag).
//!
//! ## Accessibility
//! - A `<kbd>` element; write key names people know, such as `Ctrl K`.
//!
//! ## Examples
//! ```
//! use chadcn_components::kbd::Kbd;
//! use maud::Render;
//!
//! assert!(Kbd::new("Ctrl K").render().into_string().starts_with("<kbd"));
//! ```
//! ```
//! use chadcn_components::kbd::Kbd;
//! use maud::{Render, html};
//!
//! let hint = html! { "Close with " (Kbd::new("Esc")) };
//! assert!(hint.into_string().contains("Esc</kbd>"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::Render;

/// One key or chord. Attributes go on it.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Kbd<'a> {
    keys: &'a str,
    attrs: Attrs,
}

impl<'a> Kbd<'a> {
    /// The keys as they are written on the keyboard.
    pub fn new(keys: &'a str) -> Self {
        Self {
            keys,
            attrs: Attrs::default(),
        }
    }
}

impl Attributes for Kbd<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Kbd<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "kbd")
            .attr("data-ui", "kbd")
            .finish(&["cn-kbd"], &self.attrs);
        self.keys.render_to(out);
        out.push_str("</kbd>");
    }
}
