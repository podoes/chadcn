//! A section that folds away, on the native `<details>`.
//!
//! ## Use when
//! - Settings or details most people never need: advanced options, an accordion of
//!   sections to expand and collapse.
//!
//! ## Use instead
//! - Sections of equal weight that replace each other: use
//!   [`TabPanels`](super::tabs::TabPanels).
//! - Actions behind a button: use [`Menu`](super::menu::Menu).
//!
//! ## Accessibility
//! - The native element: Enter and Space open it, its state is announced, and find in page
//!   can open it. It works without script.
//! - It cannot be built without a [`Label`], the line that is pressed.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::disclosure::Disclosure;
//! use maud::{Render, html};
//!
//! let health = Disclosure::new(Label("Health check"), html! { "GET /healthz" }).open(true);
//! assert!(health.render().into_string().contains("<summary"));
//! ```
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::disclosure::Disclosure;
//! use maud::{Render, html};
//!
//! let build = Disclosure::new(Label("Build arguments"), html! { "None yet." })
//!     .attr("data-on:toggle", "$open = el.open");
//! assert!(build.render().into_string().contains("data-on:toggle"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render};

use super::icon;

/// A line that shows and hides what is under it. Attributes go on the `<details>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Disclosure<'a> {
    label: Label<'a>,
    body: Markup,
    open: bool,
    attrs: Attrs,
}

impl<'a> Disclosure<'a> {
    /// Closed, reading `label`, with `body` inside.
    pub fn new(label: Label<'a>, body: Markup) -> Self {
        Self {
            label,
            body,
            open: false,
            attrs: Attrs::default(),
        }
    }

    /// Whether it starts open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

impl Attributes for Disclosure<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Disclosure<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "details")
            .attr("data-ui", "disclosure")
            .flag("open", self.open)
            .finish(&["cn-disclosure"], &self.attrs);
        out.push_str("<summary class=\"cn-disclosure-line\"><span>");
        self.label.0.render_to(out);
        out.push_str("</span>");
        icon::CHEVRON_RIGHT.render_to(out);
        out.push_str("</summary><div class=\"cn-disclosure-body\">");
        self.body.render_to(out);
        out.push_str("</div></details>");
    }
}
