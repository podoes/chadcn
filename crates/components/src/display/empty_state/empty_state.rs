//! What a list says when there is nothing in it yet.
//!
//! ## Use when
//! - A list, table or page has no content. Say what will appear and offer one action.
//!
//! ## Use instead
//! - Loading: show a loading [`Button`](super::button::Button) or keep the old content.
//! - A failure: use a danger [`Toast`](super::toast::Toast) or say it in place.
//!
//! ## Accessibility
//! - The title is a heading; the icon is decoration.
//!
//! ## Examples
//! ```
//! use chadcn_components::empty_state::EmptyState;
//! use maud::Render;
//!
//! let empty = EmptyState::new("No apps yet");
//! assert!(empty.render().into_string().contains("No apps yet"));
//! ```
//! ```
//! use chadcn_components::{button::{Button, Variant}, empty_state::EmptyState, icon};
//! use maud::Render;
//!
//! let empty = EmptyState::new("No apps yet")
//!     .icon(icon::INBOX)
//!     .description("Apps you deploy show up here.")
//!     .action(Button::link("New app", "/apps/new").variant(Variant::Primary).render());
//! assert!(empty.render().into_string().contains("href=\"/apps/new\""));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::{Markup, Render, html};

use super::icon::Icon;

/// An empty state. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct EmptyState<'a> {
    title: &'a str,
    description: Option<&'a str>,
    icon: Option<Icon>,
    action: Markup,
    attrs: Attrs,
}

impl<'a> EmptyState<'a> {
    /// One short line.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            icon: None,
            action: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// What will show up here.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// An icon above the title.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The one thing to do to start.
    pub fn action(mut self, action: Markup) -> Self {
        self.action = action;
        self
    }
}

impl Attributes for EmptyState<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for EmptyState<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "empty-state")
            .finish(&["cn-empty"], &self.attrs);
        html! {
            @if let Some(icon) = self.icon { span class="cn-empty-icon" { (icon) } }
            h3 { (self.title) }
            @if let Some(description) = self.description { p { (description) } }
            (self.action)
        }
        .render_to(out);
        out.push_str("</div>");
    }
}
