//! A few words about a control, on hover and keyboard focus.
//!
//! ## Use when
//! - An icon button needs its name shown to sighted users, or a short hint helps.
//!
//! ## Use instead
//! - Anything people need: write it on the page. Phones do not show tooltips.
//! - Interactive content: use [`Menu`](super::menu::Menu) or [`Dialog`](super::dialog::Dialog).
//!
//! ## Accessibility
//! - `role="tooltip"`; it describes the control unless it only repeats its name.
//! - Shows on focus as well as hover, stays while pointed at, and Escape hides it.
//!
//! ## Examples
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::{button::IconButton, icon, tooltip::Tooltip};
//! use maud::Render;
//!
//! let delete = Tooltip::new(Id::new("delete-tip"), "Delete app",
//!     IconButton::new(Label("Delete app"), icon::TRASH).render());
//! assert!(delete.render().into_string().contains("role=\"tooltip\""));
//! ```
//! ```
//! use chadcn::Id;
//! use chadcn_components::{button::Button, tooltip::Tooltip};
//! use maud::Render;
//!
//! let hint = Tooltip::new(Id::new("redeploy-tip"), "Builds the last commit again",
//!     Button::new("Redeploy").render());
//! assert!(hint.render().into_string().contains("id=\"redeploy-tip\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Tag};
use maud::{Markup, Render};

/// A control and its tooltip. Attributes go on the wrapper.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Tooltip<'a> {
    id: Id<'a>,
    text: &'a str,
    trigger: Markup,
    attrs: Attrs,
}

impl<'a> Tooltip<'a> {
    /// `trigger` must be focusable, or keyboard users never see the text.
    pub fn new(id: Id<'a>, text: &'a str, trigger: Markup) -> Self {
        Self {
            id,
            text,
            trigger,
            attrs: Attrs::default(),
        }
    }
}

impl Attributes for Tooltip<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Tooltip<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "span")
            .attr("data-ui", "tooltip")
            .finish(&["cn-tooltip-root"], &self.attrs);
        self.trigger.render_to(out);
        Tag::open(out, "span")
            .attr("id", self.id)
            .attr("role", "tooltip")
            .attr("popover", "manual")
            .finish(&["cn-tooltip"], &Attrs::default());
        self.text.render_to(out);
        out.push_str("</span></span>");
    }
}
