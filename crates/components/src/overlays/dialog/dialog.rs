//! A modal dialog on the native `<dialog>`, with a guard against losing typed input.
//!
//! ## Use when
//! - A question has to be answered before anything else, or a short form belongs to the
//!   page behind it. Say what will happen in the text.
//!
//! ## Use instead
//! - A message that needs no answer: use [`Toast`](super::toast::Toast).
//! - A short list of actions: use [`Menu`](super::menu::Menu).
//! - A long or multi step form: give it a page. A comparison or a table that needs room but
//!   belongs to the page behind it: `Dialog::wide`.
//!
//! ## Accessibility
//! - Named by its title; the browser traps focus, returns it and closes on Escape.
//! - Put `autofocus` on the safe action of a destructive question, or on the first field.
//! - When typed input would be lost by Escape or a click outside, it asks first. Cancel
//!   and Close are deliberate and close at once.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Id};
//! use chadcn_components::button::{Button, Variant};
//! use chadcn_components::dialog::Dialog;
//! use maud::{Render, html};
//!
//! const DELETE: Id<'static> = Id::new("delete-app");
//! let page = html! {
//!     (Button::new("Delete").variant(Variant::Danger).opens(DELETE))
//!     (Dialog::new(DELETE, "Delete api?")
//!         .description("The app, its domains and its volumes are removed.")
//!         .footer(html! {
//!             (Button::new("Cancel").closes(DELETE).flag("autofocus"))
//!             (Button::new("Delete app").variant(Variant::DangerSolid))
//!         }))
//! };
//! assert!(page.into_string().contains("commandfor=\"delete-app\""));
//! ```
//! ```
//! use chadcn::Id;
//! use chadcn_components::dialog::Dialog;
//! use maud::{Render, html};
//!
//! let about = Dialog::new(Id::new("about"), "About").body(html! { p { "Version 1." } });
//! assert!(about.render().into_string().contains("aria-labelledby=\"about-title\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render, html};

use super::button::{Button, IconButton, Variant};
use super::icon;

/// A modal dialog. Attributes go on the `<dialog>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Dialog<'a> {
    id: Id<'a>,
    title: &'a str,
    description: Option<&'a str>,
    body: Markup,
    footer: Markup,
    guarded: bool,
    wide: bool,
    attrs: Attrs,
}

impl<'a> Dialog<'a> {
    /// A dialog that [`Button::opens`] opens by the same `id`.
    pub fn new(id: Id<'a>, title: &'a str) -> Self {
        Self {
            id,
            title,
            description: None,
            body: Markup::default(),
            footer: Markup::default(),
            guarded: true,
            wide: false,
            attrs: Attrs::default(),
        }
    }

    /// What will happen, under the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// The content.
    pub fn body(mut self, body: Markup) -> Self {
        self.body = body;
        self
    }

    /// The actions, the safe one first.
    pub fn footer(mut self, footer: Markup) -> Self {
        self.footer = footer;
        self
    }

    /// 760px for content that needs room; on a phone, a sheet from the bottom edge.
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Closes without asking even when input was typed. For search and pickers.
    pub fn unguarded(mut self) -> Self {
        self.guarded = false;
        self
    }
}

impl Attributes for Dialog<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Dialog<'_> {
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        let title_id = format!("{id}-title");
        let description_id = self.description.map(|_| format!("{id}-description"));
        Tag::open(out, "dialog")
            .attr("data-ui", "dialog")
            .attr("id", id)
            .attr("closedby", "any")
            .attr("aria-labelledby", &title_id)
            .maybe("aria-describedby", description_id.as_deref())
            .finish(
                &["cn-dialog", if self.wide { "cn-dialog-wide" } else { "" }],
                &self.attrs,
            );
        html! {
            header class="cn-dialog-head" {
                div {
                    h2 id=(title_id) class="cn-dialog-title" { (self.title) }
                    @if let Some(description) = self.description {
                        p id=[description_id.as_deref()] class="cn-dialog-text" { (description) }
                    }
                }
                (IconButton::new(Label("Close"), icon::X).variant(Variant::Ghost).closes(self.id))
            }
            @if !self.body.0.is_empty() {
                div class="cn-dialog-body" { (self.body) }
            }
            @if !self.footer.0.is_empty() {
                footer class="cn-dialog-foot" { (self.footer) }
            }
            @if self.guarded {
                (discard_question(id))
            }
        }
        .render_to(out);
        out.push_str("</dialog>");
    }
}

/// The question `dialog.js` asks before Escape or a click outside throws input away, for a
/// `<dialog class="cn-dialog">` the app writes itself: put it inside, as a direct child.
#[must_use]
pub fn discard_question(id: &str) -> Markup {
    let title_id = format!("{id}-discard");
    html! {
        dialog class="cn-dialog cn-dialog-small" data-cn-discard closedby="closerequest"
            aria-labelledby=(title_id) {
            header class="cn-dialog-head" {
                div {
                    h2 id=(title_id) class="cn-dialog-title" { "Discard changes?" }
                    p class="cn-dialog-text" { "What you typed has not been saved." }
                }
            }
            form method="dialog" class="cn-dialog-foot" {
                (Button::new("Keep editing").submit().attr("value", "keep").flag("autofocus"))
                (Button::new("Discard").submit().variant(Variant::DangerSolid).attr("value", "discard"))
            }
        }
    }
}
