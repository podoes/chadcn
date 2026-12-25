//! The bar across the top of a page: search at the start, account and alerts at the end.
//!
//! ## Use when
//! - Controls that belong to the whole app sit above every page, inside an
//!   [`AppShell`](super::app_shell::AppShell).
//!
//! ## Use instead
//! - The title and actions of one page: use [`PageHead`](super::page_head::PageHead).
//! - Moving between sections: use [`Sidebar`](super::sidebar::Sidebar).
//!
//! ## Accessibility
//! - It adds no role of its own; the controls inside keep theirs and wrap when narrow.
//!
//! ## Examples
//! ```
//! use chadcn_components::top_bar::TopBar;
//! use maud::{Render, html};
//!
//! let bar = TopBar::new().start(html! { "Search" }).end(html! { "Account" });
//! assert!(bar.render().into_string().contains("cn-top-end"));
//! ```
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::{command_menu::CommandMenu, top_bar::TopBar};
//! use maud::Render;
//!
//! let search = CommandMenu::new(Id::new("search"), Label("Search apps, logs, settings"));
//! let bar = TopBar::new().start(search.render());
//! assert!(bar.render().into_string().contains("Ctrl K"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::{Markup, Render};

/// A row for app wide controls. Attributes go on its root.
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct TopBar {
    start: Markup,
    end: Markup,
    attrs: Attrs,
}

impl TopBar {
    /// An empty bar.
    pub fn new() -> Self {
        Self::default()
    }

    /// What is on the left, usually search.
    pub fn start(mut self, start: Markup) -> Self {
        self.start = start;
        self
    }

    /// What is on the right, such as notifications.
    pub fn end(mut self, end: Markup) -> Self {
        self.end = end;
        self
    }
}

impl Attributes for TopBar {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for TopBar {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "top-bar")
            .finish(&["cn-top"], &self.attrs);
        out.push_str("<div class=\"cn-top-start\">");
        self.start.render_to(out);
        out.push_str("</div><div class=\"cn-top-end\">");
        self.end.render_to(out);
        out.push_str("</div></div>");
    }
}
