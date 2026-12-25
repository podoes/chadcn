//! A short message in the page about what is happening or what to do next.
//!
//! ## Use when
//! - Something about this page needs saying and stays true while it is true: a failed
//!   deploy, a certificate that expires soon, a mode that is switched on.
//! - A banner with a warning above the content.
//!
//! ## Use instead
//! - Something that just happened: use [`Toast`](super::toast::Toast).
//! - A question that must be answered first: use [`Dialog`](super::dialog::Dialog).
//! - The state of one thing in a list: use [`Badge`](super::badge::Badge).
//!
//! ## Accessibility
//! - Every tone has its own icon and a spoken word as well as its colour.
//! - A danger notice is an alert and interrupts; the others are polite status messages.
//!
//! ## Examples
//! ```
//! use chadcn_components::notice::{Notice, Tone};
//! use maud::Render;
//!
//! let failed = Notice::new("Deploy failed: image pull timed out.").tone(Tone::Danger);
//! assert!(failed.render().into_string().contains("role=\"alert\""));
//! ```
//! ```
//! use chadcn_components::{button::Button, notice::Notice};
//! use maud::Render;
//!
//! let pick = Notice::new("Pick an app to connect to postgres")
//!     .floating()
//!     .action(Button::new("Cancel").render());
//! assert!(pick.render().into_string().contains("cn-notice-floating"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::{Markup, Render};

use super::icon::{self, Icon};

/// What the message is about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// What is going on or what to do: the action colour.
    #[default]
    Action,
    /// Something went well.
    Success,
    /// Something needs attention soon.
    Warning,
    /// Something failed; it is announced as an alert.
    Danger,
    /// Worth knowing, and nothing to do about it: quiet grey.
    Info,
}

impl Tone {
    const fn parts(self) -> (&'static str, Icon, &'static str) {
        match self {
            Self::Action => ("", icon::INFO, ""),
            Self::Success => ("cn-notice-success", icon::CIRCLE_CHECK, "Success: "),
            Self::Warning => ("cn-notice-warning", icon::TRIANGLE_ALERT, "Warning: "),
            Self::Danger => ("cn-notice-danger", icon::CIRCLE_ALERT, "Error: "),
            Self::Info => ("cn-notice-info", icon::INFO, ""),
        }
    }
}

/// A message in the page. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Notice<'a> {
    text: &'a str,
    tone: Tone,
    floating: bool,
    action: Markup,
    body: Markup,
    attrs: Attrs,
}

impl<'a> Notice<'a> {
    /// A message across the width of its container.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            tone: Tone::default(),
            floating: false,
            action: Markup::default(),
            body: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// A message with markup in it, such as a link in the sentence or a title line.
    pub fn markup(body: Markup) -> Self {
        Self {
            body,
            ..Self::new("")
        }
    }

    /// What the message is about.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Only as wide as its content, with a shadow, for on top of other content.
    pub fn floating(mut self) -> Self {
        self.floating = true;
        self
    }

    /// A button or link after the message.
    pub fn action(mut self, action: Markup) -> Self {
        self.action = action;
        self
    }
}

impl Attributes for Notice<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Notice<'_> {
    fn render_to(&self, out: &mut String) {
        let (class, mark, word) = self.tone.parts();
        let role = if self.tone == Tone::Danger {
            "alert"
        } else {
            "status"
        };
        Tag::open(out, "div")
            .attr("data-ui", "notice")
            .attr("role", role)
            .finish(
                &[
                    "cn-notice",
                    class,
                    if self.floating {
                        "cn-notice-floating"
                    } else {
                        ""
                    },
                ],
                &self.attrs,
            );
        mark.render_to(out);
        out.push_str("<div class=\"cn-notice-text\">");
        if !word.is_empty() {
            out.push_str("<span class=\"cn-sr\">");
            out.push_str(word);
            out.push_str("</span>");
        }
        self.text.render_to(out);
        self.body.render_to(out);
        out.push_str("</div>");
        self.action.render_to(out);
        out.push_str("</div>");
    }
}
