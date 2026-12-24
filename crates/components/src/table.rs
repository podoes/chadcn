//! A data table that scrolls sideways on small screens.
//!
//! ## Use when
//! - Several things share the same properties and are compared.
//!
//! ## Use instead
//! - One thing with many properties: use a description list (`<dl>`).
//! - No rows yet: give the table an [`EmptyState`](super::empty_state::EmptyState).
//!
//! ## Accessibility
//! - A table cannot be built without a [`Label`](chadcn::Label): it is the caption.
//! - Column headers are `<th scope="col">`.
//! - The scrolling region is focusable, so the keyboard can scroll it.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::table::{Column, Table};
//! use maud::{Render, html};
//!
//! let deploys = Table::new(Label("Deployments"))
//!     .column("Commit")
//!     .column(Column::new("Duration").numeric())
//!     .row([html! { code class="cn-mono" { "a1b2c3" } }, html! { "42 s" }]);
//! assert!(deploys.render().into_string().contains("<caption"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::{empty_state::EmptyState, table::Table};
//! use maud::Render;
//!
//! let none = Table::new(Label("Deployments"))
//!     .column("Commit")
//!     .empty(EmptyState::new("No deployments yet").render());
//! assert!(none.render().into_string().contains("No deployments yet"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render, html};

/// A column header. A `&str` converts into one.
#[derive(Debug, Clone, Copy)]
pub struct Column<'a> {
    title: &'a str,
    numeric: bool,
}

impl<'a> Column<'a> {
    /// A column of text.
    #[must_use]
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            numeric: false,
        }
    }

    /// Numbers: lined up on the right in a monospaced face.
    #[must_use]
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
}

impl<'a> From<&'a str> for Column<'a> {
    fn from(title: &'a str) -> Self {
        Self::new(title)
    }
}

/// A table. Declare the columns, then the rows. Attributes go on the root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Table<'a> {
    label: Label<'a>,
    columns: Vec<Column<'a>>,
    cells: Vec<Markup>,
    empty: Markup,
    attrs: Attrs,
}

impl<'a> Table<'a> {
    /// `label` is the caption, read out but not shown.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            columns: Vec::new(),
            cells: Vec::new(),
            empty: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// Adds a column.
    pub fn column(mut self, column: impl Into<Column<'a>>) -> Self {
        self.columns.push(column.into());
        self
    }

    /// Adds a row with one cell per column.
    ///
    /// # Panics
    /// If the number of cells is not the number of columns.
    pub fn row(mut self, cells: impl IntoIterator<Item = Markup>) -> Self {
        let before = self.cells.len();
        self.cells.extend(cells);
        let added = self.cells.len() - before;
        assert!(
            added > 0 && added == self.columns.len(),
            "chadcn table `{}`: a row has {added} cells for {} columns; declare every \
             .column(..) before the first .row(..) and pass one cell per column",
            self.label.0,
            self.columns.len()
        );
        self
    }

    /// What to show in place of the table while it has no rows.
    pub fn empty(mut self, empty: Markup) -> Self {
        self.empty = empty;
        self
    }
}

impl Attributes for Table<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Table<'_> {
    fn render_to(&self, out: &mut String) {
        let empty = self.cells.is_empty() && !self.empty.0.is_empty();
        Tag::open(out, "div")
            .attr("data-ui", "table")
            .maybe("role", (!empty).then_some("region"))
            .maybe("aria-label", (!empty).then_some(self.label.0))
            .maybe("tabindex", (!empty).then_some("0"))
            .finish(&["cn-table"], &self.attrs);
        if empty {
            self.empty.render_to(out);
        } else {
            let align = |column: &Column<'_>| column.numeric.then_some("cn-numeric");
            html! {
                table {
                    caption class="cn-sr" { (self.label.0) }
                    thead {
                        tr {
                            @for column in &self.columns {
                                th scope="col" class=[align(column)] { (column.title) }
                            }
                        }
                    }
                    tbody {
                        @for row in self.cells.chunks(self.columns.len().max(1)) {
                            tr {
                                @for (column, cell) in self.columns.iter().zip(row) {
                                    td class=[align(column)] { (cell) }
                                }
                            }
                        }
                    }
                }
            }
            .render_to(out);
        }
        out.push_str("</div>");
    }
}
