//! Where the page sits: links to the pages above it, then its own name.
//!
//! ## Use when
//! - A page is below others and someone needs the way back up: project, app, setting.
//!
//! ## Use instead
//! - Sections beside each other: use [`LinkTabs`](super::tabs::LinkTabs).
//! - Pages of one long list: use [`Pagination`](super::pagination::Pagination).
//!
//! ## Accessibility
//! - A `<nav>` named by its [`Label`] with an ordered list; the last entry has
//!   `aria-current="page"`. Separators are not read.
//! - On a phone a long trail shows only the parent, marked as the way back, and the
//!   current page.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::breadcrumb::Breadcrumb;
//! use maud::Render;
//!
//! let trail = Breadcrumb::new(Label("Breadcrumb"), "api")
//!     .parent("Projects", "/projects")
//!     .parent("chiko-web", "/projects/chiko-web");
//! assert!(trail.render().into_string().contains("aria-current=\"page\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::breadcrumb::Breadcrumb;
//! use maud::Render;
//!
//! let alone = Breadcrumb::new(Label("Breadcrumb"), "Projects");
//! assert!(!alone.render().into_string().contains("<a"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

/// The trail to a page. Attributes go on the `<nav>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Breadcrumb<'a> {
    label: Label<'a>,
    current: &'a str,
    parents: Vec<(&'a str, &'a str)>,
    attrs: Attrs,
}

impl<'a> Breadcrumb<'a> {
    /// A trail ending at `current`; `label` names the navigation.
    pub fn new(label: Label<'a>, current: &'a str) -> Self {
        Self {
            label,
            current,
            parents: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Adds a page above, outermost first.
    pub fn parent(mut self, text: &'a str, href: &'a str) -> Self {
        self.parents.push((text, href));
        self
    }
}

impl Attributes for Breadcrumb<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Breadcrumb<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "nav")
            .attr("data-ui", "breadcrumb")
            .attr("aria-label", self.label.0)
            .finish(&["cn-crumbs"], &self.attrs);
        out.push_str("<ol class=\"cn-crumbs-list\">");
        for (at, (text, href)) in self.parents.iter().enumerate() {
            let class = if at + 1 == self.parents.len() {
                "cn-crumb cn-crumb-parent"
            } else {
                "cn-crumb cn-crumb-far"
            };
            Tag::open(out, "li").finish(&[class], &Attrs::default());
            Tag::open(out, "a")
                .attr("href", href)
                .finish(&["cn-crumb-link"], &Attrs::default());
            text.render_to(out);
            out.push_str("</a></li>");
        }
        out.push_str(
            "<li class=\"cn-crumb\"><span class=\"cn-crumb-current\" aria-current=\"page\">",
        );
        self.current.render_to(out);
        out.push_str("</span></li></ol></nav>");
    }
}
