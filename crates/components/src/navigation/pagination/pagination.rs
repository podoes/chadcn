//! Page numbers with next and previous under a long list, as plain links.
//!
//! ## Use when
//! - A list is too long for one page and each page has its own address.
//!
//! ## Use instead
//! - A short list: show all of it in a [`Table`](super::table::Table).
//! - Narrowing a list down: use [`SearchField`](super::search_field::SearchField).
//!
//! ## Accessibility
//! - A `<nav>` named by its [`Label`]; the page shown is a filled box with
//!   `aria-current="page"`. Previous and next are named, and unavailable at the ends.
//! - Links, so it works without script and a page can be opened in a new tab.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::pagination::Pagination;
//! use maud::Render;
//!
//! let pages = Pagination::new(Label("Deploys"), 11, "/deploys?page={page}")
//!     .current(3)
//!     .note("41 to 60 of 214 deploys");
//! assert!(pages.render().into_string().contains("href=\"/deploys?page=4\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::pagination::Pagination;
//! use maud::Render;
//!
//! let past_the_end = Pagination::new(Label("Logs"), 2, "?page={page}").current(9);
//! assert!(past_the_end.render().into_string().contains("aria-current=\"page\" class=\"cn-page\">2<"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::icon::{self, Icon};

/// Links to the pages of a list. Attributes go on the `<nav>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Pagination<'a> {
    label: Label<'a>,
    pages: u32,
    href: &'a str,
    current: u32,
    note: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> Pagination<'a> {
    /// The first of `pages` pages; `{page}` in `href` becomes the page number.
    ///
    /// # Panics
    /// If `href` has no `{page}`, so every link would go to the same place.
    pub fn new(label: Label<'a>, pages: u32, href: &'a str) -> Self {
        assert!(
            href.contains("{page}"),
            "pagination `{}`: put {{page}} in the href, such as \"?page={{page}}\"",
            label.0
        );
        Self {
            label,
            pages,
            href,
            current: 1,
            note: None,
            attrs: Attrs::default(),
        }
    }

    /// The page shown, from 1; a number outside the range is moved into it.
    pub fn current(mut self, page: u32) -> Self {
        self.current = page;
        self
    }

    /// The range in words, such as `41 to 60 of 214 deploys`.
    pub fn note(mut self, note: &'a str) -> Self {
        self.note = Some(note);
        self
    }

    fn link(&self, out: &mut String, page: u32, current: bool) {
        Tag::open(out, "a")
            .attr("href", self.href.replace("{page}", &page.to_string()))
            .maybe("aria-current", current.then_some("page"))
            .finish(&["cn-page"], &Attrs::default());
        page.render_to(out);
        out.push_str("</a>");
    }

    /// Previous or next; `None` at an end.
    fn step(
        &self,
        out: &mut String,
        name: &'static str,
        rel: &'static str,
        icon: Icon,
        to: Option<u32>,
    ) {
        let href = to.map(|page| self.href.replace("{page}", &page.to_string()));
        Tag::open(out, "a")
            .maybe("href", href.as_deref())
            .maybe("rel", to.map(|_| rel))
            .maybe("role", to.is_none().then_some("link"))
            .maybe("aria-disabled", to.is_none().then_some("true"))
            .attr("aria-label", name)
            .finish(&["cn-page"], &Attrs::default());
        icon.render_to(out);
        out.push_str("</a>");
    }
}

/// The page numbers shown: both ends, the current one and its neighbours; `None` is a gap.
/// A gap of one page is that page.
fn shown(current: u32, pages: u32) -> impl Iterator<Item = Option<u32>> {
    let near = current.saturating_sub(1).max(1)..=current.saturating_add(1).min(pages);
    let mut all: Vec<u32> = [1, pages].into_iter().chain(near).collect();
    all.sort_unstable();
    all.dedup();
    let mut last = 0;
    all.into_iter().flat_map(move |page| {
        let before = match page - last {
            1 => None,
            2 => Some(Some(page - 1)),
            _ => Some(None),
        };
        last = page;
        before.into_iter().chain([Some(page)])
    })
}

impl Attributes for Pagination<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Pagination<'_> {
    fn render_to(&self, out: &mut String) {
        let pages = self.pages.max(1);
        let current = self.current.clamp(1, pages);
        Tag::open(out, "nav")
            .attr("data-ui", "pagination")
            .attr("aria-label", self.label.0)
            .finish(&["cn-pages"], &self.attrs);
        if let Some(note) = self.note {
            out.push_str("<span class=\"cn-pages-note\">");
            note.render_to(out);
            out.push_str("</span>");
        }
        out.push_str("<ul class=\"cn-pages-list\"><li>");
        let previous = (current > 1).then(|| current - 1);
        self.step(out, "Previous page", "prev", icon::CHEVRON_LEFT, previous);
        out.push_str("</li>");
        for page in shown(current, pages) {
            match page {
                Some(page) => {
                    out.push_str("<li>");
                    self.link(out, page, page == current);
                    out.push_str("</li>");
                }
                None => out.push_str("<li class=\"cn-pages-gap\">…</li>"),
            }
        }
        out.push_str("<li>");
        let next = (current < pages).then(|| current + 1);
        self.step(out, "Next page", "next", icon::CHEVRON_RIGHT, next);
        out.push_str("</li></ul></nav>");
    }
}
