//! The basic surface that groups content, with an optional heading, action and footer.
//!
//! ## Use when
//! - Content belongs together and needs its own heading.
//!
//! ## Use instead
//! - Nothing to show yet: use [`EmptyState`](super::empty_state::EmptyState).
//! - A question that blocks the page: use [`Dialog`](super::dialog::Dialog).
//!
//! ## Accessibility
//! - The title is an `<h2>`, so cards show up in the heading list.
//!
//! ## Examples
//! ```
//! use chadcn_components::card::Card;
//! use maud::{Render, html};
//!
//! let card = Card::new().title("Domains").body(html! { "api.example.com" });
//! assert!(card.render().into_string().contains("<h2"));
//! ```
//! ```
//! use chadcn_components::{button::Button, card::Card, table::Table};
//! use chadcn::Label;
//! use maud::{Render, html};
//!
//! let card = Card::new()
//!     .title("Deployments")
//!     .action(Button::new("Redeploy").render())
//!     .flush()
//!     .body(Table::new(Label("Deployments")).column("Commit").row([html! { "a1b2" }]).render());
//! assert!(card.render().into_string().contains("cn-card-flush"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::{Markup, Render, html};

/// A surface. Attributes go on its root.
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Card<'a> {
    title: Option<&'a str>,
    description: Option<&'a str>,
    action: Markup,
    body: Markup,
    footer: Markup,
    active: bool,
    flush: bool,
    attrs: Attrs,
}

impl<'a> Card<'a> {
    /// An empty card.
    pub fn new() -> Self {
        Self::default()
    }

    /// The heading.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// A sentence under the heading.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// A control at the end of the heading row.
    pub fn action(mut self, action: Markup) -> Self {
        self.action = action;
        self
    }

    /// The content.
    pub fn body(mut self, body: Markup) -> Self {
        self.body = body;
        self
    }

    /// Actions or notes under a divider.
    pub fn footer(mut self, footer: Markup) -> Self {
        self.footer = footer;
        self
    }

    /// Something is happening here right now, such as a deploy.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The body brings its own padding, such as a table.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }
}

impl Attributes for Card<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Card<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div").attr("data-ui", "card").finish(
            &[
                "cn-card",
                if self.active { "cn-card-active" } else { "" },
                if self.flush { "cn-card-flush" } else { "" },
            ],
            &self.attrs,
        );
        html! {
            @if self.title.is_some() || !self.action.0.is_empty() {
                div class="cn-card-head" {
                    div {
                        @if let Some(title) = self.title { h2 class="cn-card-title" { (title) } }
                        @if let Some(text) = self.description { p class="cn-card-text" { (text) } }
                    }
                    (self.action)
                }
            }
            @if !self.body.0.is_empty() { div class="cn-card-body" { (self.body) } }
            @if !self.footer.0.is_empty() { div class="cn-card-foot" { (self.footer) } }
        }
        .render_to(out);
        out.push_str("</div>");
    }
}
