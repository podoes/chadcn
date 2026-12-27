//! The top of a page: its title, a sentence about it, its actions and its tabs.
//!
//! ## Use when
//! - A page starts and needs its name and the things that can be done on it.
//!
//! ## Use instead
//! - A part of a page with its own heading: use [`Card`](super::card::Card).
//! - Controls for the whole app: use [`TopBar`](super::top_bar::TopBar).
//!
//! ## Accessibility
//! - The title is the page's `<h1>`; use one per page.
//! - Actions follow the title in reading order and wrap below it when narrow.
//!
//! ## Examples
//! ```
//! use chadcn_components::button::{Button, Variant};
//! use chadcn_components::page_head::PageHead;
//! use maud::Render;
//!
//! let head = PageHead::new("chiko-web")
//!     .description("Three apps and a database.")
//!     .actions(Button::new("Create").variant(Variant::Primary).render());
//! assert!(head.render().into_string().contains("<h1"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::{page_head::PageHead, tabs::LinkTabs};
//! use maud::Render;
//!
//! let tabs = LinkTabs::new(Label("App")).current("Overview", "/a").tab("Logs", "/a/logs");
//! let head = PageHead::new("api").tabs(tabs.render());
//! assert!(head.render().into_string().contains("cn-page-tabs"));
//! ```
//! ```
//! use chadcn_components::badge::{Badge, Tone};
//! use chadcn_components::page_head::PageHead;
//! use maud::Render;
//!
//! let head = PageHead::new("edge-1").beside(Badge::new("Online").tone(Tone::Success).render());
//! assert!(head.render().into_string().contains("</h1><span"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::{Markup, Render};

/// The heading of a page. Attributes go on the `<header>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct PageHead<'a> {
    title: &'a str,
    description: Option<&'a str>,
    mark: Markup,
    eyebrow: Markup,
    beside: Markup,
    lede: Markup,
    actions: Markup,
    tabs: Markup,
    attrs: Attrs,
}

impl<'a> PageHead<'a> {
    /// The name of the page.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            mark: Markup::default(),
            eyebrow: Markup::default(),
            beside: Markup::default(),
            lede: Markup::default(),
            actions: Markup::default(),
            tabs: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// A sentence under the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// The logo or picture of what the page is about, before the title.
    pub fn mark(mut self, mark: Markup) -> Self {
        self.mark = mark;
        self
    }

    /// What stands next to the title: a status, badges, a menu that switches the page.
    pub fn beside(mut self, beside: Markup) -> Self {
        self.beside = beside;
        self
    }

    /// The small line above the title: what the page belongs to.
    pub fn eyebrow(mut self, eyebrow: Markup) -> Self {
        self.eyebrow = eyebrow;
        self
    }

    /// The sentence about the page when it holds markup, such as a link.
    pub fn lede(mut self, lede: Markup) -> Self {
        self.lede = lede;
        self
    }

    /// Buttons at the end of the title row, the main one last.
    pub fn actions(mut self, actions: Markup) -> Self {
        self.actions = actions;
        self
    }

    /// The sections of the page, usually `LinkTabs`.
    pub fn tabs(mut self, tabs: Markup) -> Self {
        self.tabs = tabs;
        self
    }
}

impl Attributes for PageHead<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for PageHead<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "header")
            .attr("data-ui", "page-head")
            .finish(&["cn-page-head"], &self.attrs);
        out.push_str("<div class=\"cn-page-row\">");
        if !self.mark.0.is_empty() {
            out.push_str("<div class=\"cn-page-mark\">");
            self.mark.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("<div class=\"cn-page-name\">");
        if !self.eyebrow.0.is_empty() {
            out.push_str("<p class=\"cn-page-eyebrow\">");
            self.eyebrow.render_to(out);
            out.push_str("</p>");
        }
        if !self.beside.0.is_empty() {
            out.push_str("<div class=\"cn-page-line\">");
        }
        out.push_str("<h1 class=\"cn-page-title\">");
        self.title.render_to(out);
        out.push_str("</h1>");
        if !self.beside.0.is_empty() {
            self.beside.render_to(out);
            out.push_str("</div>");
        }
        if let Some(description) = self.description {
            out.push_str("<p class=\"cn-page-text\">");
            description.render_to(out);
            out.push_str("</p>");
        }
        if !self.lede.0.is_empty() {
            out.push_str("<p class=\"cn-page-text\">");
            self.lede.render_to(out);
            out.push_str("</p>");
        }
        out.push_str("</div>");
        if !self.actions.0.is_empty() {
            out.push_str("<div class=\"cn-page-actions\">");
            self.actions.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("</div>");
        if !self.tabs.0.is_empty() {
            out.push_str("<div class=\"cn-page-tabs\">");
            self.tabs.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("</header>");
    }
}
