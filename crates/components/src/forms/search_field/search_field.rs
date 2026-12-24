//! A search box: a magnifying glass, a search input and an optional keyboard hint.
//!
//! ## Use when
//! - Someone searches or filters a list by typing: services, servers, logs.
//!
//! ## Use instead
//! - Text that is saved in a form: use [`Input`](super::field::Input).
//! - A few known values to pick from: use [`SelectField`](super::field::SelectField).
//!
//! ## Accessibility
//! - It cannot be built without a [`Label`]; the label is read but not shown.
//! - A native `type="search"` input: Escape clears it and Enter submits its form.
//! - The hint only names a shortcut; an application that binds the key also sets
//!   `aria-keyshortcuts`.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::search_field::SearchField;
//! use maud::Render;
//!
//! let search = SearchField::new(Label("Search services"), "q")
//!     .placeholder("Search services, servers, logs")
//!     .flag("data-bind:q");
//! assert!(search.render().into_string().contains("type=\"search\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::search_field::SearchField;
//! use maud::Render;
//!
//! let search = SearchField::new(Label("Filter the logs"), "filter")
//!     .value("timeout")
//!     .shortcut("Ctrl K");
//! assert!(search.render().into_string().contains("<kbd class=\"cn-search-key\">Ctrl K</kbd>"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::icon;

/// A search input. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct SearchField<'a> {
    label: Label<'a>,
    name: &'a str,
    id: Option<&'a str>,
    value: Option<&'a str>,
    placeholder: Option<&'a str>,
    shortcut: Option<&'a str>,
    disabled: bool,
    attrs: Attrs,
}

impl<'a> SearchField<'a> {
    /// An empty search box submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            label,
            name,
            id: None,
            value: None,
            placeholder: None,
            shortcut: None,
            disabled: false,
            attrs: Attrs::default(),
        }
    }

    /// The control's id; without one it has none.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }

    /// The text it starts with.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// An example of what to search for. It is not the label.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// A keyboard hint on the right, such as `Ctrl K`. It does not bind the key.
    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Attributes for SearchField<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for SearchField<'_> {
    fn render_to(&self, out: &mut String) {
        out.push_str("<label data-ui=\"search-field\" class=\"cn-search\">");
        icon::SEARCH.render_to(out);
        out.push_str("<span class=\"cn-sr\">");
        self.label.0.render_to(out);
        out.push_str("</span>");
        Tag::open(out, "input")
            .maybe("id", self.id)
            .attr("name", self.name)
            .attr("type", "search")
            .maybe("value", self.value)
            .maybe("placeholder", self.placeholder)
            .flag("disabled", self.disabled)
            .finish(&["cn-search-input"], &self.attrs);
        if let Some(shortcut) = self.shortcut {
            out.push_str("<kbd class=\"cn-search-key\">");
            shortcut.render_to(out);
            out.push_str("</kbd>");
        }
        out.push_str("</label>");
    }
}
