//! Labelled form fields: text input, password, textarea, select, a value to copy and a
//! secret to reveal, with help and error text.
//!
//! ## Use when
//! - Someone types a value in a form, or picks one from a short dropdown. Every field has
//!   a visible label.
//! - A value to copy, such as a connection string or a webhook URL: [`CopyField`].
//! - A stored secret such as an API key, shown only when asked for: [`SecretField`].
//!
//! ## Use instead
//! - Yes or no in a form that is saved: use [`Checkbox`](super::choice::Checkbox).
//! - A setting that applies at once: use [`Switch`](super::choice::Switch).
//! - A long list to pick from, or options the server searches: use
//!   [`Combobox`](super::combobox::Combobox). A short list is a [`SelectField`].
//! - Searching or filtering by typing: use [`SearchField`](super::search_field::SearchField).
//! - A small count: use [`Stepper`](super::stepper::Stepper).
//! - A rough amount in a range: use [`Slider`](super::slider::Slider).
//! - A date: use [`DateInput`](super::date_picker::DateInput).
//! - A file: use [`FileDrop`](super::file_drop::FileDrop).
//! - A choice between a few options that need explaining: use
//!   [`RadioCards`](super::choice::RadioCards).
//!
//! ## Accessibility
//! - A field cannot be built without a [`Label`].
//! - Help and error text are tied to the control with `aria-describedby`; an error also
//!   sets `aria-invalid` and is announced.
//! - Browser validation turns a field red only after it was used (`:user-invalid`).
//! - A password field has no way to set a value: a secret is never written into a page.
//! - A secret field starts empty: the value is fetched when asked for and removed from the
//!   page when hidden. Its button says which it will do, and `aria-pressed` says which it
//!   did.
//! - A copy is announced; where copying is refused the value is selected for Ctrl C.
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
//!
//! ## Forms
//! A field is submitted under its `name`. A form that holds a password or another secret
//! needs `method="post"`, also when script sends it: submitted before the scripts run, a
//! form without it puts every value in the address bar, the history and the server's logs.
//!
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::field::PasswordField;
//! use maud::html;
//!
//! let form = html! {
//!     form method="post" "data-on:submit"="@post('/login')" {
//!         (PasswordField::new(Label("Password"), "password"))
//!     }
//! };
//! assert!(form.into_string().contains("method=\"post\""));
//! ```
//!
//! ## Secrets
//! [`SecretField::new`] takes the address that answers a `POST` with the secret as
//! `text/plain`. Refuse the request unless the person may see it, and send no cached copy.

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render};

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
    /// Muted text under the control; markup such as a link is allowed.
    pub help: Option<Markup>,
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
        if let Some(help) = &self.help {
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

    /// Writes a whole field: the wrapper with `data-ui`, the `<label>`, what `control`
    /// writes and the messages.
    pub fn render(&self, out: &mut String, ui: &'static str, control: impl FnOnce(&mut String)) {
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

/// The setters every field has, on its `frame`.
macro_rules! field_setters {
    () => {
        /// The control's id, when the name is not unique on the page.
        pub fn id(mut self, id: &'a str) -> Self {
            self.frame.id = Some(id);
            self
        }

        /// Muted text under the control. Takes text, or inline markup such as a link.
        pub fn help(mut self, help: impl Render) -> Self {
            self.frame.help = Some(help.render());
            self
        }

        /// The error the server found; `None` when the value is fine.
        pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
            self.frame.error = error.into();
            self
        }

        /// The form cannot be sent without it.
        pub fn required(mut self) -> Self {
            self.frame.required = true;
            self
        }

        /// Cannot be changed and is not sent.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.frame.disabled = disabled;
            self
        }
    };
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
    /// A day.
    Date,
    /// A time of day.
    Time,
    /// A day and a time, without a time zone: say which one in the label.
    DateTime,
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
            Self::Date => "date",
            Self::Time => "time",
            Self::DateTime => "datetime-local",
        }
    }
}

/// A single line input. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Input<'a> {
    frame: Frame<'a>,
    kind: InputKind,
    value: Option<&'a str>,
    placeholder: Option<&'a str>,
    autocomplete: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> Input<'a> {
    /// A text input submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            kind: InputKind::default(),
            value: None,
            placeholder: None,
            autocomplete: None,
            attrs: Attrs::default(),
        }
    }

    /// What kind of text it takes.
    pub fn kind(mut self, kind: InputKind) -> Self {
        self.kind = kind;
        self
    }

    /// The value it starts with.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// An example of what to type. It is not a label.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// The HTML `autocomplete` token.
    pub fn autocomplete(mut self, token: &'a str) -> Self {
        self.autocomplete = Some(token);
        self
    }

    field_setters!();
}

impl Attributes for Input<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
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
/// `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct PasswordField<'a> {
    frame: Frame<'a>,
    new: bool,
    attrs: Attrs,
}

impl<'a> PasswordField<'a> {
    /// The current password (`autocomplete="current-password"`).
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            new: false,
            attrs: Attrs::default(),
        }
    }

    /// A password being chosen, so password managers offer a new one.
    pub fn new_password(mut self) -> Self {
        self.new = true;
        self
    }

    field_setters!();
}

impl Attributes for PasswordField<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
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
                    if self.new {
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
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct TextArea<'a> {
    frame: Frame<'a>,
    value: &'a str,
    rows: u8,
    attrs: Attrs,
}

impl<'a> TextArea<'a> {
    /// A textarea of four rows.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            value: "",
            rows: 4,
            attrs: Attrs::default(),
        }
    }

    /// The text it starts with.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// How many lines are visible.
    pub fn rows(mut self, rows: u8) -> Self {
        self.rows = rows;
        self
    }

    field_setters!();
}

impl Attributes for TextArea<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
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

/// What a select lists, in order.
#[derive(Debug, Clone, Copy)]
enum Entry<'a> {
    Option {
        value: &'a str,
        text: &'a str,
        disabled: bool,
    },
    Group(&'a str),
}

/// A native `<select>`. Attributes go on the `<select>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct SelectField<'a> {
    frame: Frame<'a>,
    entries: Vec<Entry<'a>>,
    selected: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> SelectField<'a> {
    /// A select without options yet.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            entries: Vec::new(),
            selected: None,
            attrs: Attrs::default(),
        }
    }

    /// Adds an option that submits `value` and reads `text`.
    pub fn option(mut self, value: &'a str, text: &'a str) -> Self {
        self.entries.push(Entry::Option {
            value,
            text,
            disabled: false,
        });
        self
    }

    /// Adds an option that is listed but cannot be picked. Say why in `text`.
    pub fn disabled_option(mut self, value: &'a str, text: &'a str) -> Self {
        self.entries.push(Entry::Option {
            value,
            text,
            disabled: true,
        });
        self
    }

    /// Starts a named group: the options after it belong to it, until the next group.
    pub fn group(mut self, name: &'a str) -> Self {
        self.entries.push(Entry::Group(name));
        self
    }

    /// The value that is picked at first.
    pub fn selected(mut self, value: &'a str) -> Self {
        self.selected = Some(value);
        self
    }

    field_setters!();
}

impl Attributes for SelectField<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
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
            let mut grouped = false;
            for entry in &self.entries {
                match *entry {
                    Entry::Group(name) => {
                        if grouped {
                            out.push_str("</optgroup>");
                        }
                        grouped = true;
                        Tag::open(out, "optgroup")
                            .attr("label", name)
                            .finish(&[], &Attrs::default());
                    }
                    Entry::Option {
                        value,
                        text,
                        disabled,
                    } => {
                        Tag::open(out, "option")
                            .attr("value", value)
                            .flag("selected", self.selected == Some(value))
                            .flag("disabled", disabled)
                            .finish(&[], &Attrs::default());
                        text.render_to(out);
                        out.push_str("</option>");
                    }
                }
            }
            if grouped {
                out.push_str("</optgroup>");
            }
            out.push_str("</select>");
            icon::CHEVRON_DOWN.render_to(out);
            out.push_str("</div>");
        });
    }
}

/// A read-only value with a button that copies it, also over plain HTTP. Attributes go on
/// the `<textarea>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct CopyField<'a> {
    frame: Frame<'a>,
    value: &'a str,
    attrs: Attrs,
}

impl<'a> CopyField<'a> {
    /// Shows `value`; `name` is its id, and it is not submitted.
    pub fn new(label: Label<'a>, name: &'a str, value: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            value,
            attrs: Attrs::default(),
        }
    }

    /// The control's id, when the name is not unique on the page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.frame.id = Some(id);
        self
    }

    /// Muted text under the control. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }
}

impl Attributes for CopyField<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for CopyField<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "copy", |out| {
            out.push_str("<div class=\"cn-copy\">");
            value_box(out, frame, None, &self.attrs);
            // The parser drops one newline after `<textarea>`; keep the value's own.
            out.push('\n');
            self.value.render_to(out);
            out.push_str("</textarea>");
            Tag::open(out, "button")
                .attr("type", "button")
                .attr("aria-label", format_args!("Copy {}", frame.label.0))
                .flag("data-cn-copy-value", true)
                .finish(&["cn-button", "cn-button-secondary"], &Attrs::default());
            icon::COPY.render_to(out);
            out.push_str("<span>Copy</span></button>");
            out.push_str("<span class=\"cn-sr\" role=\"status\"></span></div>");
        });
    }
}

/// Opens the read-only box a value is shown in. A textarea, so that a long value wraps and
/// one with line breaks, such as a key, keeps them.
fn value_box(out: &mut String, frame: &Frame<'_>, placeholder: Option<&str>, attrs: &Attrs) {
    Tag::open(out, "textarea")
        .attr("id", frame.id())
        .attr("rows", 1)
        .flag("readonly", true)
        .attr("spellcheck", "false")
        .attr("autocomplete", "off")
        .maybe("placeholder", placeholder)
        .maybe("aria-describedby", frame.described_by())
        .finish(&["cn-input", "cn-textarea", "cn-value"], attrs);
}

/// A stored secret: hidden until its button asks the server for it, and removed from the
/// page when hidden again. Attributes go on the `<textarea>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct SecretField<'a> {
    frame: Frame<'a>,
    url: &'a str,
    attrs: Attrs,
}

impl<'a> SecretField<'a> {
    /// `name` is its id, and it is not submitted. A `POST` to `url` answers with the secret
    /// as `text/plain`.
    pub fn new(label: Label<'a>, name: &'a str, url: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            url,
            attrs: Attrs::default(),
        }
    }

    /// The control's id, when the name is not unique on the page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.frame.id = Some(id);
        self
    }

    /// Muted text under the control. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }
}

impl Attributes for SecretField<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for SecretField<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "secret", |out| {
            out.push_str("<div class=\"cn-password cn-secret\">");
            value_box(out, frame, Some("••••••••"), &self.attrs);
            out.push_str("</textarea>");
            Tag::open(out, "button")
                .attr("type", "button")
                .attr("aria-label", format_args!("Show {}", frame.label.0))
                .attr("aria-pressed", "false")
                .attr("data-cn-secret", self.url)
                .finish(&["cn-reveal"], &Attrs::default());
            icon::EYE.render_to(out);
            icon::EYE_OFF.render_to(out);
            out.push_str("</button></div>");
            Tag::open(out, "p")
                .attr("role", "alert")
                .flag("hidden", true)
                .finish(&["cn-error"], &Attrs::default());
            icon::CIRCLE_ALERT.render_to(out);
            out.push_str("<span></span></p>");
        });
    }
}
