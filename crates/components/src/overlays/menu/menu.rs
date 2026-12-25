//! A menu of actions behind a button, on the native popover.
//!
//! ## Use when
//! - One object has several actions. Put the destructive one last, after a separator.
//!
//! ## Use instead
//! - Picking a value for a form: use [`SelectField`](super::field::SelectField).
//! - One or two actions: show [`Button`](super::button::Button)s.
//! - Moving between sections: use [`LinkTabs`](super::tabs::LinkTabs).
//!
//! ## Accessibility
//! - `role="menu"` named by its trigger; the trigger keeps `aria-expanded`.
//! - Enter, Space or Down opens and focuses the first item; arrows, Home, End and the
//!   first letter move; Escape closes and returns focus; Tab closes.
//! - A menu cannot be built without a [`Label`], also when icon only.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Id, Label};
//! use chadcn_components::menu::{Item, Menu};
//! use maud::Render;
//!
//! let actions = Menu::new(Id::new("app-actions"), Label("Actions"))
//!     .item(Item::link("Open logs", "/apps/api/logs"))
//!     .item(Item::button("Restart").attr("data-on:click", "@post('/restart')"))
//!     .separator()
//!     .item(Item::button("Delete").danger().opens(Id::new("delete-app")));
//! assert!(actions.render().into_string().contains("role=\"menuitem\""));
//! ```
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::badge::Badge;
//! use chadcn_components::menu::{Item, Menu};
//! use maud::Render;
//!
//! let new = Menu::new(Id::new("new"), Label("New"))
//!     .primary()
//!     .item(Item::link("Stack", "/stacks/new").trailing(Badge::new("Beta").render()));
//! assert!(new.render().into_string().contains("cn-button-primary"));
//! ```
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::{icon, menu::{Item, Menu}};
//! use maud::Render;
//!
//! let row = Menu::new(Id::new("row-1"), Label("Actions for api"))
//!     .icon_only(icon::ELLIPSIS)
//!     .item(Item::link("Open", "/apps/api"));
//! assert!(row.render().into_string().contains("aria-label=\"Actions for api\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

use super::icon::{self, Icon};

/// One action or link in a [`Menu`]. Attributes go on its element.
#[derive(Debug, Clone)]
#[must_use = "a menu item does nothing until a menu holds it"]
pub struct Item<'a> {
    text: &'a str,
    href: Option<&'a str>,
    icon: Option<Icon>,
    opens: Option<Id<'a>>,
    danger: bool,
    disabled: bool,
    trailing: Markup,
    attrs: Attrs,
}

impl<'a> Item<'a> {
    /// An action.
    pub fn button(text: &'a str) -> Self {
        Self {
            text,
            href: None,
            icon: None,
            opens: None,
            danger: false,
            disabled: false,
            trailing: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// A link.
    pub fn link(text: &'a str, href: &'a str) -> Self {
        Self {
            href: Some(href),
            ..Self::button(text)
        }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A tag or a mark at the end of the row. It is read as part of the item's name.
    pub fn trailing(mut self, trailing: Markup) -> Self {
        self.trailing = trailing;
        self
    }

    /// Opens the dialog with this id.
    pub fn opens(mut self, dialog: Id<'a>) -> Self {
        self.opens = Some(dialog);
        self
    }

    /// The action destroys something.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Shown but cannot be used.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Attributes for Item<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Item<'_> {
    fn render_to(&self, out: &mut String) {
        let classes = [
            "cn-menu-item",
            if self.danger { "cn-menu-danger" } else { "" },
        ];
        let element = if let Some(href) = self.href {
            Tag::open(out, "a")
                .attr("role", "menuitem")
                .attr("tabindex", "-1")
                .maybe("href", (!self.disabled).then_some(href))
                .maybe("aria-disabled", self.disabled.then_some("true"))
                .finish(&classes, &self.attrs);
            "</a>"
        } else {
            Tag::open(out, "button")
                .attr("type", "button")
                .attr("role", "menuitem")
                .attr("tabindex", "-1")
                .maybe("command", self.opens.map(|_| "show-modal"))
                .maybe("commandfor", self.opens)
                .maybe("aria-disabled", self.disabled.then_some("true"))
                .finish(&classes, &self.attrs);
            "</button>"
        };
        if let Some(icon) = self.icon {
            icon.render_to(out);
        }
        self.text.render_to(out);
        if !self.trailing.0.is_empty() {
            out.push_str("<span class=\"cn-menu-after\">");
            self.trailing.render_to(out);
            out.push_str("</span>");
        }
        out.push_str(element);
    }
}

#[derive(Debug, Clone)]
enum Entry<'a> {
    Item(Box<Item<'a>>),
    Heading(&'a str),
    Separator,
    Content(Markup),
}

/// A button and the menu it opens. Attributes go on the button.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Menu<'a> {
    id: Id<'a>,
    label: Label<'a>,
    icon: Option<Icon>,
    align_end: bool,
    variant: &'static str,
    disabled: bool,
    trigger: Option<(&'a str, Markup)>,
    entries: Vec<Entry<'a>>,
    attrs: Attrs,
}

impl<'a> Menu<'a> {
    /// A menu whose button reads `label`. `id` must be unique on the page.
    pub fn new(id: Id<'a>, label: Label<'a>) -> Self {
        Self {
            id,
            label,
            icon: None,
            align_end: false,
            variant: "cn-button-secondary",
            disabled: false,
            trigger: None,
            entries: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Draws the button as this icon; the label stays its accessible name.
    pub fn icon_only(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The button opens the main action of a view, as a primary `Button` does.
    pub fn primary(mut self) -> Self {
        self.variant = "cn-button-primary";
        self
    }

    /// The button has no outline, for a row of a list or a toolbar.
    pub fn ghost(mut self) -> Self {
        self.variant = "cn-button-ghost";
        self
    }

    /// The menu cannot be opened.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A button the app draws: its classes and what is in it, such as an avatar. The
    /// menu's label stays its accessible name.
    pub fn trigger(mut self, class: &'a str, content: Markup) -> Self {
        self.trigger = Some((class, content));
        self
    }

    /// Items the app draws, for what [`Item`] cannot hold: a mark before the text, a form.
    /// Give each the class `cn-menu-item`; the script gives it its role.
    pub fn content(mut self, content: Markup) -> Self {
        self.entries.push(Entry::Content(content));
        self
    }

    /// Lines the menu up with the right edge of the button.
    pub fn align_end(mut self) -> Self {
        self.align_end = true;
        self
    }

    /// Adds an action or link.
    pub fn item(mut self, item: Item<'a>) -> Self {
        self.entries.push(Entry::Item(Box::new(item)));
        self
    }

    /// Adds a title over the items that follow.
    pub fn heading(mut self, text: &'a str) -> Self {
        self.entries.push(Entry::Heading(text));
        self
    }

    /// Adds a line between groups.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
}

impl Attributes for Menu<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Menu<'_> {
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        out.push_str("<div data-ui=\"menu\" class=\"cn-menu-root\">");
        let drawn = self.trigger.as_ref();
        let classes = match drawn {
            Some((class, _)) => [class, "", ""],
            None => [
                "cn-button",
                self.variant,
                if self.icon.is_some() {
                    "cn-button-square"
                } else {
                    ""
                },
            ],
        };
        Tag::open(out, "button")
            .attr("type", "button")
            .attr("id", format_args!("{id}-trigger"))
            .attr("popovertarget", id)
            .attr("aria-haspopup", "menu")
            .attr("aria-expanded", "false")
            .maybe(
                "aria-label",
                (self.icon.is_some() || drawn.is_some()).then_some(self.label.0),
            )
            .flag("disabled", self.disabled)
            .finish(&classes, &self.attrs);
        if let Some((_, content)) = drawn {
            content.render_to(out);
        } else if let Some(icon) = self.icon {
            icon.render_to(out);
        } else {
            out.push_str("<span>");
            self.label.0.render_to(out);
            out.push_str("</span>");
            icon::CHEVRON_DOWN.render_to(out);
        }
        out.push_str("</button>");
        Tag::open(out, "div")
            .attr("id", id)
            .attr("role", "menu")
            .attr("aria-labelledby", format_args!("{id}-trigger"))
            .attr("popover", "auto")
            .finish(
                &["cn-menu", if self.align_end { "cn-menu-end" } else { "" }],
                &Attrs::default(),
            );
        for entry in &self.entries {
            match entry {
                Entry::Item(item) => item.render_to(out),
                Entry::Content(content) => content.render_to(out),
                Entry::Heading(text) => {
                    out.push_str("<div class=\"cn-menu-heading\" role=\"presentation\">");
                    text.render_to(out);
                    out.push_str("</div>");
                }
                Entry::Separator => {
                    out.push_str("<div class=\"cn-menu-line\" role=\"separator\"></div>");
                }
            }
        }
        out.push_str("</div></div>");
    }
}
