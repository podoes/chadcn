//! The page layout of an application: a sidebar, a top bar and the content. On a phone
//! the sidebar is a drawer for the navigation.
//!
//! ## Use when
//! - Every page of an app shares one layout: the sidebar, and drawer navigation on a phone.
//!
//! ## Use instead
//! - A sign in page or a page with nothing to navigate: write the content alone.
//! - A panel that opens for one task: use [`Dialog`](super::dialog::Dialog).
//!
//! ## Accessibility
//! - A "Skip to content" link is the first thing Tab reaches; the content is a `<main>`.
//! - The drawer is a native popover: the menu button says whether it is open, Escape or a
//!   press outside closes it and focus returns to the button. While it is open the page
//!   behind cannot be reached.
//! - It adapts to its own width, not the window's.
//!
//! ## Examples
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::app_shell::AppShell;
//! use chadcn_components::sidebar::{NavGroup, NavItem, Sidebar};
//! use maud::{Render, html};
//!
//! let nav = Sidebar::new(Label("Main"))
//!     .group(NavGroup::new().item(NavItem::new("Projects", "/projects").current()));
//! let page = AppShell::new(Id::new("shell"), nav.render())
//!     .content(html! { h1 { "Projects" } });
//! assert!(page.render().into_string().contains("aria-label=\"Open menu\""));
//! ```
//! ```
//! use chadcn::Id;
//! use chadcn_components::{app_shell::AppShell, top_bar::TopBar};
//! use maud::{Render, html};
//!
//! let page = AppShell::new(Id::new("shell"), html! { nav { "Links" } })
//!     .top(TopBar::new().end(html! { "Account" }).render());
//! assert!(page.render().into_string().contains("Account"));
//! ```

use std::borrow::Cow;

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

use super::button::{IconButton, Variant};
use super::icon::{self, Icon};

const MENU: Icon = Icon::new(r#"<path d="M4 6h16"/><path d="M4 12h16"/><path d="M4 18h16"/>"#);

/// The frame around a page. Attributes go on its root. The sidebar is `--cn-sidebar-width`
/// wide (234px) and `--cn-sidebar` colours it, when a theme or the app sets them.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct AppShell<'a> {
    id: Id<'a>,
    sidebar: Markup,
    top: Markup,
    content: Markup,
    drawer: Option<&'a str>,
    main: Option<&'a str>,
    drawer_label: Option<Label<'a>>,
    above: Markup,
    below: Markup,
    menu_at_end: bool,
    menu_label: Label<'a>,
    attrs: Attrs,
}

impl<'a> AppShell<'a> {
    /// A frame with this navigation, usually a `Sidebar`. `id` is unique on the page.
    pub fn new(id: Id<'a>, sidebar: Markup) -> Self {
        Self {
            id,
            sidebar,
            top: Markup::default(),
            content: Markup::default(),
            drawer: None,
            main: None,
            drawer_label: None,
            above: Markup::default(),
            below: Markup::default(),
            menu_at_end: false,
            menu_label: Label("Open menu"),
            attrs: Attrs::default(),
        }
    }

    /// The ids of the sidebar and of the content, when links or scripts name them.
    pub fn ids(mut self, drawer: &'a str, content: &'a str) -> Self {
        self.drawer = Some(drawer);
        self.main = Some(content);
        self
    }

    /// Names the sidebar as a region of its own.
    pub fn drawer_label(mut self, label: Label<'a>) -> Self {
        self.drawer_label = Some(label);
        self
    }

    /// What is between the top bar and the content, such as a trail.
    pub fn above(mut self, above: Markup) -> Self {
        self.above = above;
        self
    }

    /// What follows the frame's columns, such as a tab bar for a phone.
    pub fn below(mut self, below: Markup) -> Self {
        self.below = below;
        self
    }

    /// Names the button that opens the drawer.
    pub fn menu_label(mut self, label: Label<'a>) -> Self {
        self.menu_label = label;
        self
    }

    /// On a phone, the button that opens the sidebar ends the top bar instead of starting it.
    pub fn menu_at_end(mut self) -> Self {
        self.menu_at_end = true;
        self
    }

    /// The bar above the content, usually a `TopBar`.
    pub fn top(mut self, top: Markup) -> Self {
        self.top = top;
        self
    }

    /// The page itself.
    pub fn content(mut self, content: Markup) -> Self {
        self.content = content;
        self
    }
}

impl Attributes for AppShell<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for AppShell<'_> {
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        let drawer = self
            .drawer
            .map_or_else(|| Cow::Owned(format!("{id}-drawer")), Cow::Borrowed);
        let content = self
            .main
            .map_or_else(|| Cow::Owned(format!("{id}-content")), Cow::Borrowed);
        let drawer: &str = &drawer;
        let open = || {
            IconButton::new(self.menu_label, MENU)
                .class("cn-shell-open")
                .attr("popovertarget", drawer)
        };
        Tag::open(out, "div")
            .attr("data-ui", "app-shell")
            .attr("id", id)
            .finish(&["cn-shell"], &self.attrs);
        Tag::open(out, "a")
            .attr("href", format_args!("#{content}"))
            .finish(&["cn-shell-skip"], &Attrs::default());
        out.push_str("Skip to content</a><div class=\"cn-shell-grid\">");
        Tag::open(out, "div")
            .attr("id", drawer)
            .attr("popover", "auto")
            .maybe("role", self.drawer_label.map(|_| "complementary"))
            .maybe("aria-label", self.drawer_label.map(|label| label.0))
            .finish(&["cn-shell-side"], &Attrs::default());
        IconButton::new(Label("Close menu"), icon::X)
            .variant(Variant::Ghost)
            .class("cn-shell-close")
            .attr("popovertarget", drawer)
            .attr("popovertargetaction", "hide")
            .render_to(out);
        self.sidebar.render_to(out);
        out.push_str("</div><div class=\"cn-shell-main\"><header class=\"cn-shell-top\">");
        if !self.menu_at_end {
            open().render_to(out);
        }
        self.top.render_to(out);
        if self.menu_at_end {
            open().render_to(out);
        }
        out.push_str("</header>");
        self.above.render_to(out);
        Tag::open(out, "main")
            .attr("id", &content)
            .attr("tabindex", "-1")
            .finish(&["cn-shell-content"], &Attrs::default());
        self.content.render_to(out);
        out.push_str("</main></div></div>");
        self.below.render_to(out);
        out.push_str("</div>");
    }
}
