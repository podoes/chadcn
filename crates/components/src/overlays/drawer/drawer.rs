//! A panel that slides in from the side and covers part of the page: details or a longer
//! form.
//!
//! ## Use when
//! - Looking at or editing one item of a list without losing the place in the list.
//! - A form is too long for a dialog but belongs to the page behind it.
//!
//! ## Use instead
//! - A question or a form of a few fields: use [`Dialog`](super::dialog::Dialog).
//! - A few controls beside a button: use [`Popover`](super::popover::Popover).
//! - Navigation on a phone: [`AppShell`](super::app_shell::AppShell) has it.
//!
//! ## Accessibility
//! - A modal `<dialog>` named by its title: the browser keeps the focus inside, closes it on
//!   Escape or a press outside, and returns the focus.
//! - Title and actions stay in view while the content scrolls.
//! - When typed input would be lost by Escape or a click outside, it asks first.
//!
//! ## Examples
//! ```
//! use chadcn::Id;
//! use chadcn_components::button::{Button, Variant};
//! use chadcn_components::drawer::Drawer;
//! use maud::html;
//!
//! const EDIT: Id<'static> = Id::new("edit-app");
//! let page = html! {
//!     (Button::new("Edit").opens(EDIT))
//!     (Drawer::new(EDIT, "Edit api")
//!         .body(html! { p { "The form." } })
//!         .footer(html! {
//!             (Button::new("Cancel").closes(EDIT))
//!             (Button::new("Save").variant(Variant::Primary))
//!         }))
//! };
//! assert!(page.into_string().contains("commandfor=\"edit-app\""));
//! ```
//! ```
//! use chadcn::Id;
//! use chadcn_components::drawer::Drawer;
//! use maud::{Render, html};
//!
//! let details = Drawer::new(Id::new("deploy"), "Deploy a1b2c3")
//!     .description("Started 4 minutes ago.")
//!     .start()
//!     .body(html! { p { "The log." } });
//! assert!(details.render().into_string().contains("aria-labelledby=\"deploy-title\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render, html};

use super::button::{IconButton, Variant};
use super::dialog::discard_question;
use super::icon;

/// A modal panel at the side. Attributes go on the `<dialog>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Drawer<'a> {
    id: Id<'a>,
    title: &'a str,
    description: Option<&'a str>,
    body: Markup,
    footer: Markup,
    start: bool,
    attrs: Attrs,
}

impl<'a> Drawer<'a> {
    /// A drawer that a `Button` opens with `opens` and the same `id`.
    pub fn new(id: Id<'a>, title: &'a str) -> Self {
        Self {
            id,
            title,
            description: None,
            body: Markup::default(),
            footer: Markup::default(),
            start: false,
            attrs: Attrs::default(),
        }
    }

    /// A line under the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// The content, which scrolls when it is long.
    pub fn body(mut self, body: Markup) -> Self {
        self.body = body;
        self
    }

    /// The actions, always in view, the safe one first.
    pub fn footer(mut self, footer: Markup) -> Self {
        self.footer = footer;
        self
    }

    /// Comes in from the left instead of the right.
    pub fn start(mut self) -> Self {
        self.start = true;
        self
    }
}

impl Attributes for Drawer<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Drawer<'_> {
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        let title_id = format!("{id}-title");
        let description_id = self.description.map(|_| format!("{id}-description"));
        Tag::open(out, "dialog")
            .attr("data-ui", "drawer")
            .attr("id", id)
            .attr("closedby", "any")
            .attr("aria-labelledby", &title_id)
            .maybe("aria-describedby", description_id.as_deref())
            .finish(
                &["cn-drawer", if self.start { "cn-drawer-start" } else { "" }],
                &self.attrs,
            );
        html! {
            header class="cn-drawer-head" {
                div {
                    h2 id=(title_id) class="cn-dialog-title" { (self.title) }
                    @if let Some(description) = self.description {
                        p id=[description_id.as_deref()] class="cn-dialog-text" { (description) }
                    }
                }
                (IconButton::new(Label("Close"), icon::X).variant(Variant::Ghost).closes(self.id))
            }
            div class="cn-drawer-body" { (self.body) }
            @if !self.footer.0.is_empty() {
                footer class="cn-drawer-foot" { (self.footer) }
            }
            (discard_question(id))
        }
        .render_to(out);
        out.push_str("</dialog>");
    }
}
