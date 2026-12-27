//! Rows of things: an icon, a title, a line about it, how it stands and what to do with it.
//!
//! ## Use when
//! - A list of things of one kind, each told apart by its name: rules, channels, incidents.
//! - Each row has a status or buttons of its own.
//!
//! ## Use instead
//! - Things compared by several properties: use [`Table`](super::table::Table).
//! - Labels with their values: use [`KeyValue`](super::key_value::KeyValue).
//! - Nothing in the list yet: use [`EmptyState`](super::empty_state::EmptyState).
//!
//! ## Accessibility
//! - A `List` cannot be built without a [`Label`]: it names the `<ul>`.
//! - A row that opens something is a link named by its title; the whole row can be clicked,
//!   and the buttons in it still work.
//! - The icon is decoration. Say its meaning in the status.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::badge::{self, Badge};
//! use chadcn_components::{icon, list_item::{List, ListItem, Tone}};
//! use maud::Render;
//!
//! let scans = List::new(Label("Image scans")).item(
//!     ListItem::new("storefront")
//!         .href("/apps/1/security")
//!         .icon(icon::CHECK)
//!         .tone(Tone::Success)
//!         .detail("Application in Shop")
//!         .status(Badge::new("Clean").tone(badge::Tone::Success).render()),
//! );
//! assert!(scans.render().into_string().contains("href=\"/apps/1/security\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::{button::{Button, Size}, card::Card, list_item::{List, ListItem}};
//! use maud::Render;
//!
//! let rules = List::new(Label("Rules")).item(
//!     ListItem::new("Failures to chat")
//!         .detail("Deploy failed, Server down")
//!         .actions(Button::new("Turn off").size(Size::Small).render()),
//! );
//! let card = Card::new().title("Rules").flush().body(rules.render());
//! assert!(card.render().into_string().contains("Turn off"));
//! ```

use chadcn::{Attributes, Attrs, Icon, Label, Tag};
use maud::{Markup, Render};

/// What the icon of a row says by its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Nothing to say, or not known.
    #[default]
    Neutral,
    /// All is well.
    Success,
    /// Needs a look.
    Warning,
    /// Broken.
    Danger,
    /// New or picked.
    Action,
}

/// Rows under one name. They reach the edges, so put it in a [`Card`](super::card::Card)
/// that is `flush`. Attributes go on the `<ul>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct List<'a> {
    label: Label<'a>,
    items: Vec<ListItem<'a>>,
    attrs: Attrs,
}

impl<'a> List<'a> {
    /// A list without rows.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            items: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Adds a row.
    pub fn item(mut self, item: ListItem<'a>) -> Self {
        self.items.push(item);
        self
    }
}

impl Attributes for List<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for List<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "ul")
            .attr("data-ui", "list")
            .attr("aria-label", self.label.0)
            .finish(&["cn-list"], &self.attrs);
        for item in &self.items {
            item.render_to(out);
        }
        out.push_str("</ul>");
    }
}

/// One row of a [`List`]. Attributes go on the `<li>`.
#[derive(Debug, Clone)]
#[must_use = "a row does nothing until a list holds it"]
pub struct ListItem<'a> {
    title: &'a str,
    mono: bool,
    href: Option<&'a str>,
    icon: Option<Icon>,
    tone: Tone,
    detail: Markup,
    status: Markup,
    actions: Markup,
    attrs: Attrs,
}

impl<'a> ListItem<'a> {
    /// A row that shows only its title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            mono: false,
            href: None,
            icon: None,
            tone: Tone::Neutral,
            detail: Markup::default(),
            status: Markup::default(),
            actions: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// The title is code: a key, a domain, a user name.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Where the row leads.
    pub fn href(mut self, href: &'a str) -> Self {
        self.href = Some(href);
        self
    }

    /// An icon before the title.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The colour of the icon; neutral without it.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Muted text under the title. Takes text, or inline markup such as a link.
    pub fn detail(mut self, detail: impl Render) -> Self {
        self.detail = detail.render();
        self
    }

    /// How it stands, such as a `Badge`.
    pub fn status(mut self, status: Markup) -> Self {
        self.status = status;
        self
    }

    /// Buttons at the end of the row; on a narrow screen they go under the text.
    pub fn actions(mut self, actions: Markup) -> Self {
        self.actions = actions;
        self
    }
}

impl Attributes for ListItem<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for ListItem<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "li").finish(&["cn-list-item"], &self.attrs);
        if let Some(icon) = self.icon {
            out.push_str(match self.tone {
                Tone::Neutral => "<span class=\"cn-list-icon\">",
                Tone::Success => "<span class=\"cn-list-icon cn-list-icon-success\">",
                Tone::Warning => "<span class=\"cn-list-icon cn-list-icon-warning\">",
                Tone::Danger => "<span class=\"cn-list-icon cn-list-icon-danger\">",
                Tone::Action => "<span class=\"cn-list-icon cn-list-icon-action\">",
            });
            icon.render_to(out);
            out.push_str("</span>");
        }
        out.push_str("<div class=\"cn-list-text\">");
        let class = ["cn-list-title", if self.mono { "cn-list-mono" } else { "" }];
        if let Some(href) = self.href {
            Tag::open(out, "a")
                .attr("href", href)
                .finish(&class, &Attrs::default());
            self.title.render_to(out);
            out.push_str("</a>");
        } else {
            Tag::open(out, "span").finish(&class, &Attrs::default());
            self.title.render_to(out);
            out.push_str("</span>");
        }
        if !self.detail.0.is_empty() {
            out.push_str("<div class=\"cn-list-detail\">");
            self.detail.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("</div>");
        for (class, part) in [
            ("cn-list-status", &self.status),
            ("cn-list-actions", &self.actions),
        ] {
            if !part.0.is_empty() {
                Tag::open(out, "div").finish(&[class], &Attrs::default());
                part.render_to(out);
                out.push_str("</div>");
            }
        }
        out.push_str("</li>");
    }
}
