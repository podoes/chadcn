//! A file drop: a dashed box that takes a dropped file, or a click to choose one.
//!
//! ## Use when
//! - Someone uploads a file, such as a compose file or a backup.
//!
//! ## Use instead
//! - A path or an address of a file that is already somewhere: use
//!   [`Input`](super::field::Input).
//!
//! ## Accessibility
//! - A native file input covers the box: it is focused and opened with the keyboard, takes
//!   dropped files and works without script.
//! - It cannot be built without a [`Label`], which names the file that is wanted.
//! - The chosen file names are announced.
//! - The form needs `enctype="multipart/form-data"`. `accept` filters the picker only, so
//!   the server checks what arrives.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::file_drop::FileDrop;
//! use maud::Render;
//!
//! let compose = FileDrop::new(Label("Drop compose.yml here"), "compose")
//!     .accept(".yml,.yaml")
//!     .required();
//! assert!(compose.render().into_string().contains("type=\"file\""));
//! ```
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::file_drop::FileDrop;
//! use maud::Render;
//!
//! let certs = FileDrop::new(Label("Drop certificates here"), "certs")
//!     .hint("PEM files, or click to choose them")
//!     .multiple()
//!     .attr("data-on:change", "@post('/certs')");
//! assert!(certs.render().into_string().contains("multiple"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;
use super::icon;

/// A file input drawn as a drop target. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct FileDrop<'a> {
    frame: Frame<'a>,
    hint: &'a str,
    accept: Option<&'a str>,
    multiple: bool,
    attrs: Attrs,
}

impl<'a> FileDrop<'a> {
    /// Takes one file of any kind, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            hint: "or click to choose a file",
            accept: None,
            multiple: false,
            attrs: Attrs::default(),
        }
    }

    /// The line under the label.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    /// File types the picker offers, as in HTML: `.yml,.yaml` or `image/*`.
    pub fn accept(mut self, accept: &'a str) -> Self {
        self.accept = Some(accept);
        self
    }

    /// Takes several files.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// The control's id, when the name is not unique on the page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.frame.id = Some(id);
        self
    }

    /// Muted text under the box. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }

    /// The error the server found; `None` when the file is fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// The form cannot be sent without a file.
    pub fn required(mut self) -> Self {
        self.frame.required = true;
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }
}

impl Attributes for FileDrop<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for FileDrop<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let id = frame.id();
        // The name is the label alone; the hint, the choice and the messages describe it.
        let mut described = format!("{id}-hint {id}-chosen");
        if let Some(messages) = frame.described_by() {
            described.push(' ');
            described.push_str(&messages);
        }
        Tag::open(out, "div")
            .attr("data-ui", "file-drop")
            .finish(&["cn-field"], &Attrs::default());
        out.push_str("<label class=\"cn-drop\">");
        icon::UPLOAD.render_to(out);
        Tag::open(out, "span")
            .attr("id", format_args!("{id}-chosen"))
            .attr("role", "status")
            .finish(&["cn-drop-chosen"], &Attrs::default());
        out.push_str("</span>");
        Tag::open(out, "span")
            .attr("id", format_args!("{id}-label"))
            .finish(&["cn-drop-title"], &Attrs::default());
        frame.label.0.render_to(out);
        out.push_str("</span>");
        Tag::open(out, "span")
            .attr("id", format_args!("{id}-hint"))
            .finish(&["cn-drop-hint"], &Attrs::default());
        self.hint.render_to(out);
        out.push_str("</span><span class=\"cn-drop-swap\" aria-hidden=\"true\">");
        out.push_str("Drop another one to swap it</span>");
        Tag::open(out, "input")
            .attr("id", id)
            .attr("name", frame.name)
            .attr("type", "file")
            .maybe("accept", self.accept)
            .attr("aria-labelledby", format_args!("{id}-label"))
            .attr("aria-describedby", described)
            .maybe("aria-invalid", frame.invalid())
            .flag("multiple", self.multiple)
            .flag("required", frame.required)
            .flag("disabled", frame.disabled)
            .finish(&["cn-drop-input"], &self.attrs);
        out.push_str("</label>");
        frame.messages(out);
        out.push_str("</div>");
    }
}
