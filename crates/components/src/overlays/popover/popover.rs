//! A button that opens a small panel beside it, for a few controls or a short text.
//!
//! ## Use when
//! - A few controls would crowd the page: the filters of a list, display options, a share
//!   link. The page behind stays usable.
//!
//! ## Use instead
//! - A list of actions: use [`Menu`](super::menu::Menu).
//! - A few words about a control: use [`Tooltip`](super::tooltip::Tooltip).
//! - Something that has to be answered: use [`Dialog`](super::dialog::Dialog).
//! - More than fits in a small panel: use [`Drawer`](super::drawer::Drawer).
//!
//! ## Accessibility
//! - The native popover: Escape or a press outside closes it and the focus returns to the
//!   button, which says whether it is open. It works without script.
//! - The panel is a dialog named by its button. Put `autofocus` on its first field to go there.
//! - A button closes it with the attributes `popovertarget`, the id, and
//!   `popovertargetaction="hide"`.
//!
//! ## Examples
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::choice::Checkbox;
//! use chadcn_components::popover::Popover;
//! use maud::{Render, html};
//!
//! let filters = Popover::new(Id::new("filters"), Label("Filters")).body(html! {
//!     (Checkbox::new(Label("Only failing"), "failing"))
//! });
//! assert!(filters.render().into_string().contains("popovertarget=\"filters\""));
//! ```
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::{icon, popover::Popover};
//! use maud::{Render, html};
//!
//! let about = Popover::new(Id::new("about-limit"), Label("About this limit"))
//!     .icon_only(icon::INFO)
//!     .align_end()
//!     .body(html! { p { "The plan sets it." } });
//! assert!(about.render().into_string().contains("aria-label=\"About this limit\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

use super::icon::Icon;

/// A button and the panel it opens. Attributes go on the button.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Popover<'a> {
    id: Id<'a>,
    label: Label<'a>,
    icon: Option<Icon>,
    icon_only: bool,
    align_end: bool,
    disabled: bool,
    body: Markup,
    attrs: Attrs,
}

impl<'a> Popover<'a> {
    /// A panel whose button reads `label`. `id` must be unique on the page.
    pub fn new(id: Id<'a>, label: Label<'a>) -> Self {
        Self {
            id,
            label,
            icon: None,
            icon_only: false,
            align_end: false,
            disabled: false,
            body: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Draws the button as this icon; the label stays its accessible name.
    pub fn icon_only(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.icon_only = true;
        self
    }

    /// Lines the panel up with the right edge of the button.
    pub fn align_end(mut self) -> Self {
        self.align_end = true;
        self
    }

    /// The panel cannot be opened.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What the panel holds, one below the other.
    pub fn body(mut self, body: Markup) -> Self {
        self.body = body;
        self
    }
}

impl Attributes for Popover<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Popover<'_> {
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        out.push_str("<div data-ui=\"popover\" class=\"cn-popover-root\">");
        Tag::open(out, "button")
            .attr("type", "button")
            .attr("id", format_args!("{id}-trigger"))
            .attr("popovertarget", id)
            .attr("aria-haspopup", "dialog")
            .maybe("aria-label", self.icon_only.then_some(self.label.0))
            .flag("disabled", self.disabled)
            .finish(
                &[
                    "cn-button",
                    "cn-button-secondary",
                    if self.icon_only {
                        "cn-button-square"
                    } else {
                        ""
                    },
                ],
                &self.attrs,
            );
        if let Some(icon) = self.icon {
            icon.render_to(out);
        }
        if !self.icon_only {
            out.push_str("<span>");
            self.label.0.render_to(out);
            out.push_str("</span>");
        }
        out.push_str("</button>");
        Tag::open(out, "div")
            .attr("id", id)
            .attr("popover", "auto")
            .attr("role", "dialog")
            .attr("aria-labelledby", format_args!("{id}-trigger"))
            .attr(
                "data-cn-anchored",
                if self.align_end { "end" } else { "start" },
            )
            .finish(&["cn-popover"], &Attrs::default());
        self.body.render_to(out);
        out.push_str("</div></div>");
    }
}
