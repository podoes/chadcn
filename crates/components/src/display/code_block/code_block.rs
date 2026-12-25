//! Preformatted text in a sunken well, with an optional copy button.
//!
//! ## Use when
//! - Showing text to copy: an install command, a config file, a generated unit or a token.
//!
//! ## Use instead
//! - Output that keeps arriving: use [`LogView`](super::log_view::LogView).
//! - Keys to press: use [`Kbd`](super::kbd::Kbd).
//! - Text someone edits: use [`TextArea`](super::field::TextArea).
//!
//! ## Accessibility
//! - The text is a region named by its [`Label`] that the keyboard can focus and scroll.
//! - Copying is announced. Where the browser refuses, the text is selected instead.
//! - Without script the copy button is not shown.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::code_block::CodeBlock;
//! use maud::Render;
//!
//! let install = CodeBlock::new(Label("Install command"), "cargo install podkit").copy();
//! assert!(install.render().into_string().contains("data-cn-copy"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::code_block::CodeBlock;
//! use maud::Render;
//!
//! let unit = CodeBlock::new(Label("Quadlet unit"), "[Container]\nImage=nginx");
//! assert!(unit.render().into_string().contains("<pre"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::button::{Button, Size};

/// Text with its spaces and lines kept. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct CodeBlock<'a> {
    label: Label<'a>,
    code: &'a str,
    copy: bool,
    attrs: Attrs,
}

impl<'a> CodeBlock<'a> {
    /// Shows `code` as it is.
    pub fn new(label: Label<'a>, code: &'a str) -> Self {
        Self {
            label,
            code,
            copy: false,
            attrs: Attrs::default(),
        }
    }

    /// Adds a button that copies the text.
    pub fn copy(mut self) -> Self {
        self.copy = true;
        self
    }
}

impl Attributes for CodeBlock<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for CodeBlock<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "code-block")
            .finish(&["cn-code"], &self.attrs);
        Tag::open(out, "pre")
            .attr("role", "region")
            .attr("aria-label", self.label.0)
            .attr("tabindex", "0")
            .finish(&["cn-code-text"], &Attrs::default());
        out.push_str("<code>");
        self.code.render_to(out);
        out.push_str("</code></pre>");
        if self.copy {
            out.push_str("<div class=\"cn-code-copy\">");
            Button::new("Copy")
                .size(Size::Small)
                .attr("data-cn-copy", "")
                .render_to(out);
            out.push_str("<span class=\"cn-sr\" role=\"status\"></span></div>");
        }
        out.push_str("</div>");
    }
}
