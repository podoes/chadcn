//! A short code from an app, an email or a text message, one box for each digit.
//!
//! ## Use when
//! - Signing in or confirming something with a second factor: a 6 digit verification code.
//!
//! ## Use instead
//! - A recovery code or an API key, with letters or longer: use
//!   [`Input`](super::field::Input).
//! - A password: use [`PasswordField`](super::field::PasswordField).
//!
//! ## Accessibility
//! - One real input under the boxes: a screen reader reads one field, and a phone and a
//!   password manager offer the code they received. It works without script.
//! - A pasted code may have spaces or dashes; they are left out.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::one_time_code::OneTimeCode;
//! use maud::Render;
//!
//! let code = OneTimeCode::new(Label("Code from your authenticator app"), "code")
//!     .required()
//!     .flag("data-bind:code");
//! assert!(code.render().into_string().contains("autocomplete=\"one-time-code\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::one_time_code::OneTimeCode;
//! use maud::Render;
//!
//! let code = OneTimeCode::new(Label("Code"), "sms").digits(4).error("That code has expired.");
//! assert!(code.render().into_string().contains("maxlength=\"4\""));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;

/// A labelled input for a code of digits. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct OneTimeCode<'a> {
    frame: Frame<'a>,
    digits: u8,
    value: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> OneTimeCode<'a> {
    /// Six digits submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            digits: 6,
            value: None,
            attrs: Attrs::default(),
        }
    }

    /// How many digits the code has, from 4 to 8.
    ///
    /// # Panics
    /// If it is less than 4 or more than 8.
    pub fn digits(mut self, digits: u8) -> Self {
        assert!(
            (4..=8).contains(&digits),
            "one time code `{}`: digits({digits}) is not from 4 to 8",
            self.frame.name
        );
        self.digits = digits;
        self
    }

    /// The code it starts with, such as one that was refused.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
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
}

impl Attributes for OneTimeCode<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for OneTimeCode<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "one-time-code", |out| {
            out.push_str(if self.digits > 6 {
                "<div class=\"cn-otp cn-otp-many\">"
            } else {
                "<div class=\"cn-otp\">"
            });
            for _ in 0..self.digits {
                out.push_str("<span class=\"cn-otp-box\"></span>");
            }
            Tag::open(out, "input")
                .attr("id", frame.id())
                .attr("name", frame.name)
                .attr("type", "text")
                .attr("inputmode", "numeric")
                .attr("autocomplete", "one-time-code")
                .attr("pattern", format_args!("[0-9]{{{}}}", self.digits))
                .attr("maxlength", self.digits)
                .attr("title", format_args!("{} digits", self.digits))
                .maybe("value", self.value)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-otp-input"], &self.attrs);
            out.push_str("</div>");
        });
    }
}
