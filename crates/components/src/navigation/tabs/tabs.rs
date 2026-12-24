//! Tabs: links between sections of a page, or panels switched in place.
//!
//! ## Use when
//! - `LinkTabs` when each section has its own URL. Prefer it: it needs no script.
//! - `TabPanels` when all sections are already on the page.
//!
//! ## Use instead
//! - A value in a form: use [`RadioCards`](super::choice::RadioCards).
//! - Actions: use [`Menu`](super::menu::Menu).
//!
//! ## Accessibility
//! - Link tabs are a `<nav>` of links with `aria-current="page"`, not ARIA tabs.
//! - Panel tabs follow the ARIA tabs pattern: one tab stop, arrows, Home and End.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::tabs::LinkTabs;
//! use maud::Render;
//!
//! let nav = LinkTabs::new(Label("App")).current("Overview", "/a").tab("Logs", "/a/logs");
//! assert!(nav.render().into_string().contains("aria-current=\"page\""));
//! ```
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::tabs::TabPanels;
//! use maud::{Render, html};
//!
//! let settings = TabPanels::new(Id::new("settings"), Label("Settings"))
//!     .panel("General", html! { "Name" })
//!     .panel("Danger zone", html! { "Delete" });
//! assert!(settings.render().into_string().contains("role=\"tabpanel\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

/// Links to the sections of a page. Attributes go on the `<nav>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct LinkTabs<'a> {
    label: Label<'a>,
    tabs: Vec<(&'a str, &'a str, bool)>,
    attrs: Attrs,
}

impl<'a> LinkTabs<'a> {
    /// `label` names the navigation.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            tabs: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Adds a link to another section.
    pub fn tab(mut self, text: &'a str, href: &'a str) -> Self {
        self.tabs.push((text, href, false));
        self
    }

    /// Adds the link of the section being shown.
    pub fn current(mut self, text: &'a str, href: &'a str) -> Self {
        self.tabs.push((text, href, true));
        self
    }
}

impl Attributes for LinkTabs<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for LinkTabs<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "nav")
            .attr("data-ui", "link-tabs")
            .attr("aria-label", self.label.0)
            .finish(&["cn-tabs"], &self.attrs);
        for (text, href, current) in &self.tabs {
            Tag::open(out, "a")
                .attr("href", href)
                .maybe("aria-current", current.then_some("page"))
                .finish(&["cn-tab"], &Attrs::default());
            text.render_to(out);
            out.push_str("</a>");
        }
        out.push_str("</nav>");
    }
}

/// Sections of one page, one visible at a time. Attributes go on the root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct TabPanels<'a> {
    id: Id<'a>,
    label: Label<'a>,
    panels: Vec<(&'a str, Markup)>,
    selected: usize,
    attrs: Attrs,
}

impl<'a> TabPanels<'a> {
    /// `label` names the list of tabs; `id` must be unique on the page.
    pub fn new(id: Id<'a>, label: Label<'a>) -> Self {
        Self {
            id,
            label,
            panels: Vec::new(),
            selected: 0,
            attrs: Attrs::default(),
        }
    }

    /// Adds a tab and its content.
    pub fn panel(mut self, title: &'a str, content: Markup) -> Self {
        self.panels.push((title, content));
        self
    }

    /// The panel shown first, counted from 0.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
}

impl Attributes for TabPanels<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for TabPanels<'_> {
    /// # Panics
    /// If `selected` is not the index of a panel.
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        assert!(
            self.selected < self.panels.len(),
            "chadcn tab-panels `{id}`: selected({}) but there are {} panels; add .panel(..) or \
             select an index below that",
            self.selected,
            self.panels.len()
        );
        Tag::open(out, "div")
            .attr("data-ui", "tab-panels")
            .attr("id", id)
            .finish(&[], &self.attrs);
        Tag::open(out, "div")
            .attr("role", "tablist")
            .attr("aria-label", self.label.0)
            .finish(&["cn-tabs"], &Attrs::default());
        for (index, (title, _)) in self.panels.iter().enumerate() {
            let selected = index == self.selected;
            Tag::open(out, "button")
                .attr("type", "button")
                .attr("role", "tab")
                .attr("id", format_args!("{id}-tab-{index}"))
                .attr("aria-controls", format_args!("{id}-panel-{index}"))
                .attr("aria-selected", selected)
                .maybe("tabindex", (!selected).then_some("-1"))
                .finish(&["cn-tab"], &Attrs::default());
            title.render_to(out);
            out.push_str("</button>");
        }
        out.push_str("</div>");
        for (index, (_, content)) in self.panels.iter().enumerate() {
            Tag::open(out, "div")
                .attr("role", "tabpanel")
                .attr("id", format_args!("{id}-panel-{index}"))
                .attr("aria-labelledby", format_args!("{id}-tab-{index}"))
                .attr("tabindex", "0")
                .flag("hidden", index != self.selected)
                .finish(&["cn-tab-panel"], &Attrs::default());
            content.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("</div>");
    }
}
