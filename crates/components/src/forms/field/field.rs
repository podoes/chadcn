//! Labelled form fields: text input, password, textarea and select, with help and error text.
//!
//! ## Use when
//! - Someone types or picks a value in a form. Every field has a visible label.
//!
//! ## Use instead
//! - Yes or no in a form that is saved: use [`Checkbox`](super::choice::Checkbox).
//! - A setting that applies at once: use [`Switch`](super::choice::Switch).
//! - A choice between a few options that need explaining: use
//!   [`RadioCards`](super::choice::RadioCards).
//!
//! ## Accessibility
//! - A field cannot be built without a [`Label`].
//! - Help and error text are tied to the control with `aria-describedby`; an error also
//!   sets `aria-invalid` and is announced.
//! - Browser validation turns a field red only after it was used (`:user-invalid`).
//! - A password field has no way to set a value: a secret is never written into a page.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::field::{Input, InputKind};
//! use maud::Render;
//!
//! let email = Input::new(Label("Email"), "email")
//!     .kind(InputKind::Email)
//!     .required()
//!     .error("Enter an email address.")
//!     .flag("data-bind:email");
//! assert!(email.render().into_string().contains("aria-invalid=\"true\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::field::SelectField;
//! use maud::Render;
//!
//! let region = SelectField::new(Label("Region"), "region")
//!     .option("eu", "Europe")
//!     .option("us", "United States")
//!     .selected("us");
//! assert!(region.render().into_string().contains("value=\"us\" selected"));
//! ```

use chadcn::{Attrs, Label, Tag};
use chadcn_macros::component;
use maud::Render;

use super::icon;

/// The label, the messages and the ids every field shares.
#[derive(Debug, Clone)]
pub struct Frame<'a> {
    /// The visible label.
    pub label: Label<'a>,
    /// The name the value is submitted as.
    pub name: &'a str,
    /// The control's id when it is not the name.
    pub id: Option<&'a str>,
    /// Muted text under the control.
    pub help: Option<&'a str>,
    /// What is wrong with the value.
    pub error: Option<&'a str>,
    /// The form cannot be sent without it.
    pub required: bool,
    /// Cannot be changed and is not sent.
    pub disabled: bool,
}

impl<'a> Frame<'a> {
    /// An empty field.
    #[must_use]
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            label,
            name,
            id: None,
            help: None,
            error: None,
            required: false,
            disabled: false,
        }
    }

    /// The control's id.
    #[must_use]
    pub fn id(&self) -> &'a str {
        self.id.unwrap_or(self.name)
    }

    /// The `aria-invalid` value.
    #[must_use]
    pub fn invalid(&self) -> Option<&'static str> {
        self.error.map(|_| "true")
    }

    /// The `aria-describedby` value for the messages that exist.
    #[must_use]
    pub fn described_by(&self) -> Option<String> {
        let id = self.id();
        match (self.help.is_some(), self.error.is_some()) {
            (false, false) => None,
            (true, false) => Some(format!("{id}-help")),
            (false, true) => Some(format!("{id}-error")),
            (true, true) => Some(format!("{id}-help {id}-error")),
        }
    }

    /// Writes the help and error text.
    pub fn messages(&self, out: &mut String) {
        if let Some(help) = self.help {
            Tag::open(out, "p")
                .attr("id", format_args!("{}-help", self.id()))
                .finish(&["cn-help"], &Attrs::default());
            help.render_to(out);
            out.push_str("</p>");
        }
        if let Some(error) = self.error {
            Tag::open(out, "p")
                .attr("id", format_args!("{}-error", self.id()))
                .attr("role", "alert")
                .finish(&["cn-error"], &Attrs::default());
            icon::CIRCLE_ALERT.render_to(out);
            out.push_str("<span>");
            error.render_to(out);
            out.push_str("</span></p>");
        }
    }

    /// The wrapper and the `<label>`, then `control`, then the messages.
    fn render(&self, out: &mut String, ui: &'static str, control: impl FnOnce(&mut String)) {
        Tag::open(out, "div")
            .attr("data-ui", ui)
            .finish(&["cn-field"], &Attrs::default());
        Tag::open(out, "label")
            .attr("for", self.id())
            .finish(&["cn-label"], &Attrs::default());
        self.label.0.render_to(out);
        out.push_str("</label>");
        control(out);
        self.messages(out);
        out.push_str("</div>");
    }
}

/// The `type` of a single line input. Passwords have [`PasswordField`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InputKind {
    /// Any text.
    #[default]
    Text,
    /// An email address.
    Email,
    /// A web address.
    Url,
    /// A number.
    Number,
    /// A search term.
    Search,
    /// A phone number.
    Tel,
}

impl InputKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Url => "url",
            Self::Number => "number",
            Self::Search => "search",
            Self::Tel => "tel",
        }
    }
}

/// A single line input. Attributes go on the `<input>`.
#[component(field, new = "A text input submitted as `name`.")]
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Input<'a> {
    frame: Frame<'a>,
    /// What kind of text it takes.
    #[set]
    kind: InputKind,
    /// The value it starts with.
    #[set]
    value: Option<&'a str>,
    /// An example of what to type. It is not a label.
    #[set]
    placeholder: Option<&'a str>,
    /// The HTML `autocomplete` token.
    #[set]
    autocomplete: Option<&'a str>,
    attrs: Attrs,
}

impl Render for Input<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "input", |out| {
            Tag::open(out, "input")
                .attr("id", frame.id())
                .attr("name", frame.name)
                .attr("type", self.kind.as_str())
                .maybe("value", self.value)
                .maybe("placeholder", self.placeholder)
                .maybe("autocomplete", self.autocomplete)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input"], &self.attrs);
        });
    }
}

/// A password input with a button that shows what was typed. Attributes go on the
/// A password input with a button that shows what was typed. Attributes go on the
/// `<input>`.
#[component(
    field,
    new = "The current password (`autocomplete=\"current-password\"`)."
)]
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct PasswordField<'a> {
    frame: Frame<'a>,
    /// A password being chosen, so password managers offer a new one.
    #[flag]
    new_password: bool,
    attrs: Attrs,
}

impl Render for PasswordField<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "password", |out| {
            out.push_str("<div class=\"cn-password\">");
            Tag::open(out, "input")
                .attr("id", frame.id())
                .attr("name", frame.name)
                .attr("type", "password")
                .attr(
                    "autocomplete",
                    if self.new_password {
                        "new-password"
                    } else {
                        "current-password"
                    },
                )
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input"], &self.attrs);
            out.push_str(
                "<button type=\"button\" class=\"cn-reveal\" data-cn-reveal \
                 aria-label=\"Show password\" aria-pressed=\"false\">",
            );
            icon::EYE.render_to(out);
            icon::EYE_OFF.render_to(out);
            out.push_str("</button></div>");
        });
    }
}

/// A multi line input. Attributes go on the `<textarea>`.
#[component(field, new = "A textarea of four rows.")]
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct TextArea<'a> {
    frame: Frame<'a>,
    /// The text it starts with.
    #[set]
    value: &'a str,
    /// How many lines are visible.
    #[set]
    #[start(4)]
    rows: u8,
    attrs: Attrs,
}

impl Render for TextArea<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "textarea", |out| {
            Tag::open(out, "textarea")
                .attr("id", frame.id())
                .attr("name", frame.name)
                .attr("rows", self.rows)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input", "cn-textarea"], &self.attrs);
            // The parser drops one newline after `<textarea>`; keep the value's own.
            out.push('\n');
            self.value.render_to(out);
            out.push_str("</textarea>");
        });
    }
}

/// A native `<select>`. Attributes go on the `<select>`.
#[component(field, new = "A select without options yet.")]
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct SelectField<'a> {
    frame: Frame<'a>,
    options: Vec<(&'a str, &'a str)>,
    /// The value that is picked at first.
    #[set]
    selected: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> SelectField<'a> {
    /// Adds an option that submits `value` and reads `text`.
    pub fn option(mut self, value: &'a str, text: &'a str) -> Self {
        self.options.push((value, text));
        self
    }
}

impl Render for SelectField<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "select", |out| {
            out.push_str("<div class=\"cn-select\">");
            Tag::open(out, "select")
                .attr("id", frame.id())
                .attr("name", frame.name)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input"], &self.attrs);
            for (value, text) in &self.options {
                Tag::open(out, "option")
                    .attr("value", value)
                    .flag("selected", self.selected == Some(*value))
                    .finish(&[], &Attrs::default());
                text.render_to(out);
                out.push_str("</option>");
            }
            out.push_str("</select>");
            icon::CHEVRON_DOWN.render_to(out);
            out.push_str("</div>");
        });
    }
}
