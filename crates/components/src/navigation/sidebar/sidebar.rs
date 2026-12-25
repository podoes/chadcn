//! The main navigation: groups of links and folders that open and close.
//!
//! ## Use when
//! - An app has several places to go and some of them belong together. Put it in an
//!   [`AppShell`](super::app_shell::AppShell).
//!
//! ## Use instead
//! - Sections of one page: use [`LinkTabs`](super::tabs::LinkTabs).
//! - Where the page sits below others: use [`Breadcrumb`](super::breadcrumb::Breadcrumb).
//! - A few actions on one object: use [`Menu`](super::menu::Menu).
//!
//! ## Accessibility
//! - A `<nav>` named by its [`Label`], holding lists of links; group titles are headings.
//! - The page shown is a filled row with `aria-current="page"`, set by `NavItem::current`.
//! - A folder is a native `<details>`: Enter or Space opens it and it says whether it is.
//! - A closed folder still shows the current item and those marked `NavItem::stays`.
//! - Actions sit beside their link, never inside it.
//!
//! ## Saving open folders
//! The sidebar stores nothing. The server draws each folder with `NavFolder::open`, from
//! wherever the app keeps it. When someone opens or closes one, the folder fires a
//! bubbling `cn-fold` event with `detail.id` (the folder's id) and `detail.open`. Listen
//! for it, for example with `data-on:cn-fold`, and save it.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Id, Label};
//! use chadcn_components::sidebar::{NavFolder, NavGroup, NavItem, Sidebar};
//! use maud::Render;
//!
//! let apps = NavFolder::new(Id::new("folder-apps"), "Apps")
//!     .open(true)
//!     .attr("data-on:cn-fold", "@post('/folders/' + evt.detail.id + '?open=' + evt.detail.open)")
//!     .item(NavItem::new("web", "/apps/web").current());
//! let nav = Sidebar::new(Label("Main"))
//!     .group(NavGroup::new().item(NavItem::new("Projects", "/projects")))
//!     .group(NavGroup::new().title("chiko-web").folder(apps));
//! assert!(nav.render().into_string().contains("aria-current=\"page\""));
//! ```
//! ```
//! use chadcn_components::{badge::{Badge, Tone}, sidebar::NavItem};
//! use maud::Render;
//!
//! let servers = NavItem::new("Servers", "/servers")
//!     .badge(Badge::new("1 down").tone(Tone::Danger).render());
//! assert!(servers.render().into_string().contains("1 down"));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

use super::icon::{self, Icon};

const FOLDER: Icon = Icon::new(
    r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#,
);
const FOLDER_OPEN: Icon = Icon::new(
    r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.2 10H20a2 2 0 0 1 1.9 2.5l-1.5 6a2 2 0 0 1-2 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.7.9l.8 1.2a2 2 0 0 0 1.7.9H18a2 2 0 0 1 2 2v2"/>"#,
);

/// One link in the sidebar. Attributes go on the `<a>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct NavItem<'a> {
    text: &'a str,
    href: &'a str,
    icon: Option<Icon>,
    badge: Markup,
    actions: Markup,
    current: bool,
    stays: bool,
    mark: Markup,
    row: Attrs,
    attrs: Attrs,
}

impl<'a> NavItem<'a> {
    /// A link to `href`.
    pub fn new(text: &'a str, href: &'a str) -> Self {
        Self {
            text,
            href,
            icon: None,
            badge: Markup::default(),
            actions: Markup::default(),
            current: false,
            stays: false,
            mark: Markup::default(),
            row: Attrs::default(),
            attrs: Attrs::default(),
        }
    }

    /// The app's own drawing in place of an [`Icon`].
    pub fn mark(mut self, mark: Markup) -> Self {
        self.mark = mark;
        self
    }

    /// Attributes of the row around the link and its actions, such as a drag target.
    pub fn row(mut self, attrs: Attrs) -> Self {
        self.row = attrs;
        self
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Something that needs a look, at the end of the row, such as a `Badge`.
    pub fn badge(mut self, badge: Markup) -> Self {
        self.badge = badge;
        self
    }

    /// Controls beside the link, such as a small menu.
    pub fn actions(mut self, actions: Markup) -> Self {
        self.actions = actions;
        self
    }

    /// This is the page being shown.
    pub fn current(mut self) -> Self {
        self.current = true;
        self
    }

    /// Stays in sight while its folder is closed, for something that is failing or running.
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }
}

impl Attributes for NavItem<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for NavItem<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "nav-item")
            .finish(&["cn-nav-row"], &self.row);
        Tag::open(out, "a")
            .attr("href", self.href)
            .maybe("aria-current", self.current.then_some("page"))
            .finish(&["cn-nav-link"], &self.attrs);
        if !self.mark.0.is_empty() {
            self.mark.render_to(out);
        } else if let Some(icon) = self.icon {
            icon.render_to(out);
        }
        out.push_str("<span class=\"cn-nav-text\">");
        self.text.render_to(out);
        out.push_str("</span>");
        self.badge.render_to(out);
        out.push_str("</a>");
        if !self.actions.0.is_empty() {
            out.push_str("<span class=\"cn-nav-actions\">");
            self.actions.render_to(out);
            out.push_str("</span>");
        }
        out.push_str("</div>");
    }
}

#[derive(Debug, Clone)]
enum Entry<'a> {
    Item(Box<NavItem<'a>>),
    Folder(Box<NavFolder<'a>>),
}

/// The setter `NavGroup` and `NavFolder` share.
macro_rules! entry_setters {
    () => {
        /// Adds a link.
        pub fn item(mut self, item: NavItem<'a>) -> Self {
            self.entries.push(Entry::Item(Box::new(item)));
            self
        }

        /// Adds a folder, which may hold folders of its own.
        pub fn folder(mut self, folder: NavFolder<'a>) -> Self {
            self.entries.push(Entry::Folder(Box::new(folder)));
            self
        }
    };
}

fn list(out: &mut String, class: &str, entries: &[Entry<'_>]) {
    out.push_str("<ul class=\"");
    out.push_str(class);
    out.push_str("\">");
    for entry in entries {
        out.push_str("<li>");
        match entry {
            Entry::Item(item) => item.render_to(out),
            Entry::Folder(folder) => folder.render_to(out),
        }
        out.push_str("</li>");
    }
    out.push_str("</ul>");
}

/// The items below `entries` that stay in sight, and how many do not.
fn split<'e, 'a>(entries: &'e [Entry<'a>], kept: &mut Vec<&'e NavItem<'a>>) -> usize {
    let mut hidden = 0;
    for entry in entries {
        match entry {
            Entry::Item(item) if item.current || item.stays => kept.push(item),
            Entry::Item(_) => hidden += 1,
            Entry::Folder(folder) => hidden += split(&folder.entries, kept),
        }
    }
    hidden
}

/// Links that open and close together. Attributes go on the `<details>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct NavFolder<'a> {
    id: Id<'a>,
    name: &'a str,
    open: bool,
    entries: Vec<Entry<'a>>,
    mark: Markup,
    badge: Markup,
    actions: Markup,
    row: Attrs,
    uncounted: bool,
    once: bool,
    attrs: Attrs,
}

impl<'a> NavFolder<'a> {
    /// A closed folder. `id` is unique on the page and names it in the `cn-fold` event.
    pub fn new(id: Id<'a>, name: &'a str) -> Self {
        Self {
            id,
            name,
            open: false,
            entries: Vec::new(),
            mark: Markup::default(),
            badge: Markup::default(),
            actions: Markup::default(),
            row: Attrs::default(),
            uncounted: false,
            once: false,
            attrs: Attrs::default(),
        }
    }

    /// Never draws a link twice, for links that carry ids: what stays in sight is left out of
    /// the list inside a closed folder. The app draws the folder again when it opens or closes.
    pub fn listed_once(mut self) -> Self {
        self.once = true;
        self
    }

    /// Closed, it does not say how much it holds: for pages that are always the same.
    pub fn uncounted(mut self) -> Self {
        self.uncounted = true;
        self
    }

    /// The app's own drawing in place of the folder.
    pub fn mark(mut self, mark: Markup) -> Self {
        self.mark = mark;
        self
    }

    /// Something that needs a look, after the name.
    pub fn badge(mut self, badge: Markup) -> Self {
        self.badge = badge;
        self
    }

    /// Controls beside the folder's name, such as a small menu.
    pub fn actions(mut self, actions: Markup) -> Self {
        self.actions = actions;
        self
    }

    /// Attributes of the box around the folder, such as a drop target.
    pub fn row(mut self, attrs: Attrs) -> Self {
        self.row = attrs;
        self
    }

    /// Whether it is drawn open; give it what the app saved.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    entry_setters!();
}

impl Attributes for NavFolder<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for NavFolder<'_> {
    fn render_to(&self, out: &mut String) {
        let mut kept = Vec::new();
        let hidden = split(&self.entries, &mut kept);
        Tag::open(out, "div").attr("data-ui", "nav-folder").finish(
            &[if self.actions.0.is_empty() {
                ""
            } else {
                "cn-nav-acted"
            }],
            &self.row,
        );
        Tag::open(out, "details")
            .attr("id", self.id)
            .attr("data-cn-open", self.open)
            .flag("open", self.open)
            .finish(&["cn-nav-folder"], &self.attrs);
        out.push_str("<summary class=\"cn-nav-link\">");
        if self.mark.0.is_empty() {
            out.push_str("<span class=\"cn-nav-shut\">");
            FOLDER.render_to(out);
            out.push_str("</span><span class=\"cn-nav-wide\">");
            FOLDER_OPEN.render_to(out);
            out.push_str("</span>");
        } else {
            self.mark.render_to(out);
        }
        out.push_str("<span class=\"cn-nav-text\">");
        self.name.render_to(out);
        out.push_str("</span>");
        self.badge.render_to(out);
        if hidden > 0 && !self.uncounted {
            out.push_str("<span class=\"cn-nav-count\">");
            hidden.render_to(out);
            out.push_str(if kept.is_empty() {
                "<span class=\"cn-sr\"> inside</span></span>"
            } else {
                " more</span>"
            });
        }
        icon::CHEVRON_RIGHT.render_to(out);
        out.push_str("</summary>");
        if self.once && self.open {
            kept.clear();
        }
        if self.once && !kept.is_empty() {
            let rest: Vec<_> = self
                .entries
                .iter()
                .filter(|entry| !matches!(entry, Entry::Item(item) if item.current || item.stays))
                .cloned()
                .collect();
            list(out, "cn-nav-list cn-nav-sub", &rest);
        } else {
            list(out, "cn-nav-list cn-nav-sub", &self.entries);
        }
        out.push_str("</details>");
        if !self.actions.0.is_empty() {
            out.push_str("<span class=\"cn-nav-actions cn-nav-folder-actions\">");
            self.actions.render_to(out);
            out.push_str("</span>");
        }
        if !kept.is_empty() {
            out.push_str("<ul class=\"cn-nav-list cn-nav-sub cn-nav-kept\">");
            for item in kept {
                out.push_str("<li>");
                item.render_to(out);
                out.push_str("</li>");
            }
            out.push_str("</ul>");
        }
        out.push_str("</div>");
    }
}

/// Links and folders under an optional title.
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct NavGroup<'a> {
    title: Option<&'a str>,
    actions: Markup,
    entries: Vec<Entry<'a>>,
    attrs: Attrs,
}

impl<'a> NavGroup<'a> {
    /// A group without a title.
    pub fn new() -> Self {
        Self::default()
    }

    /// The heading over the group.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Controls at the end of the title row, such as a button that adds a folder.
    pub fn actions(mut self, actions: Markup) -> Self {
        self.actions = actions;
        self
    }

    entry_setters!();
}

impl Attributes for NavGroup<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for NavGroup<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "nav-group")
            .finish(&["cn-nav-group"], &self.attrs);
        if self.title.is_some() || !self.actions.0.is_empty() {
            out.push_str("<div class=\"cn-nav-head\">");
            if let Some(title) = self.title {
                out.push_str("<h2 class=\"cn-nav-title\">");
                title.render_to(out);
                out.push_str("</h2>");
            }
            if !self.actions.0.is_empty() {
                out.push_str("<span class=\"cn-nav-actions\">");
                self.actions.render_to(out);
                out.push_str("</span>");
            }
            out.push_str("</div>");
        }
        list(out, "cn-nav-list", &self.entries);
        out.push_str("</div>");
    }
}

/// The navigation. Attributes go on the `<nav>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Sidebar<'a> {
    label: Label<'a>,
    header: Markup,
    lead: Markup,
    groups: Vec<NavGroup<'a>>,
    footer: Markup,
    attrs: Attrs,
}

impl<'a> Sidebar<'a> {
    /// An empty sidebar; `label` names the navigation.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            header: Markup::default(),
            lead: Markup::default(),
            groups: Vec::new(),
            footer: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// What is above the links, such as the logo.
    pub fn header(mut self, header: Markup) -> Self {
        self.header = header;
        self
    }

    /// What is at the top of the scrolling part, above the groups.
    pub fn lead(mut self, lead: Markup) -> Self {
        self.lead = lead;
        self
    }

    /// Adds a group of links.
    pub fn group(mut self, group: NavGroup<'a>) -> Self {
        self.groups.push(group);
        self
    }

    /// What stays at the bottom, such as the account.
    pub fn footer(mut self, footer: Markup) -> Self {
        self.footer = footer;
        self
    }
}

impl Attributes for Sidebar<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Sidebar<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "nav")
            .attr("data-ui", "sidebar")
            .attr("aria-label", self.label.0)
            .finish(&["cn-sidebar"], &self.attrs);
        if !self.header.0.is_empty() {
            out.push_str("<div class=\"cn-sidebar-head\">");
            self.header.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("<div class=\"cn-sidebar-body\">");
        self.lead.render_to(out);
        for group in &self.groups {
            group.render_to(out);
        }
        out.push_str("</div>");
        if !self.footer.0.is_empty() {
            out.push_str("<div class=\"cn-sidebar-foot\">");
            self.footer.render_to(out);
            out.push_str("</div>");
        }
        out.push_str("</nav>");
    }
}
