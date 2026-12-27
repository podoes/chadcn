//! A table the server sorts, filters and pages, with rows to select and act on together.
//!
//! ## Use when
//! - A long list of records is worked with: sorted by a column, narrowed down, and several
//!   rows restarted, archived or deleted in bulk.
//!
//! ## Use instead
//! - A few rows to read and compare: use [`Table`](super::table::Table).
//! - One thing with many properties: use [`KeyValue`](super::key_value::KeyValue).
//!
//! ## Accessibility
//! - A sorted column says so with `aria-sort`; its header is a link, so sorting works
//!   without script and keeps its address.
//! - Every checkbox is named after its row. The first cell of a row is its header.
//! - The number of selected rows is announced. Shift and a click selects all between.
//! - The table scrolls sideways in a region the keyboard can reach.
//!
//! ## Sorting, filtering and pages
//! The table shows what the server gives it. Put the filters in [`DataTable::toolbar`] and
//! a [`Pagination`](super::pagination::Pagination) in [`DataTable::footer`], and keep the
//! other parameters in every address: `?q=api&sort={sort}`.
//!
//! ## Acting on rows
//! [`DataTable::bulk`] adds a checkbox to each row and shows the buttons once one is
//! ticked. They sit in a form that posts `selected`, once for each row, to the address you
//! give; the button's own `name` and `value` say which it was. Check on the server that the
//! person may do it to each of them.
//!
//! ## Examples
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::data_table::{DataColumn, DataTable, Order};
//! use maud::{Render, html};
//!
//! let apps = DataTable::new(Id::new("apps"), Label("Apps"))
//!     .sort_href("/apps?q=api&sort={sort}")
//!     .sorted("memory", Order::Descending)
//!     .column(DataColumn::new("Name").sort("name"))
//!     .column(DataColumn::new("Memory").sort("memory").numeric())
//!     .row("7", Label("api"), [html! { "api" }, html! { "212 MB" }]);
//! let html = apps.render().into_string();
//! assert!(html.contains("href=\"/apps?q=api&amp;sort=name\""));
//! assert!(html.contains("aria-sort=\"descending\""));
//! ```
//! ```
//! use chadcn::{Attributes, Id, Label};
//! use chadcn_components::button::Button;
//! use chadcn_components::data_table::DataTable;
//! use maud::{Render, html};
//!
//! let apps = DataTable::new(Id::new("apps"), Label("Apps"))
//!     .column("Name")
//!     .bulk("/apps/bulk", html! {
//!         (Button::new("Restart").submit().attr("name", "do").attr("value", "restart"))
//!     })
//!     .row("7", Label("api"), [html! { "api" }]);
//! assert!(apps.render().into_string().contains("aria-label=\"Select api\""));
//! ```

use chadcn::{Attributes, Attrs, Icon, Id, Label, Tag};
use maud::{Markup, Render, html};

use super::button::{Button, Size, Variant};

const UNSORTED: Icon = Icon::new(r#"<path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/>"#);
const UP: Icon = Icon::new(r#"<path d="M12 19V5"/><path d="m5 12 7-7 7 7"/>"#);
const DOWN: Icon = Icon::new(r#"<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>"#);

/// Which way a column is sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Smallest, first or oldest on top.
    Ascending,
    /// Largest, last or newest on top.
    Descending,
}

/// A column header. A `&str` converts into one.
#[derive(Debug, Clone, Copy)]
#[must_use = "a column does nothing until a table holds it"]
pub struct DataColumn<'a> {
    title: &'a str,
    sort: Option<&'a str>,
    numeric: bool,
}

impl<'a> DataColumn<'a> {
    /// A column of text. One titled `""` holds the actions of each row.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            sort: None,
            numeric: false,
        }
    }

    /// The rows can be sorted by it; the server knows it as `key`.
    pub fn sort(mut self, key: &'a str) -> Self {
        self.sort = Some(key);
        self
    }

    /// Numbers: lined up on the right in a monospaced face.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
}

impl<'a> From<&'a str> for DataColumn<'a> {
    fn from(title: &'a str) -> Self {
        Self::new(title)
    }
}

/// A table of records. Declare the columns, then the rows. Attributes go on the root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct DataTable<'a> {
    id: Id<'a>,
    label: Label<'a>,
    columns: Vec<DataColumn<'a>>,
    rows: Vec<(&'a str, Label<'a>)>,
    cells: Vec<Markup>,
    selected: Vec<&'a str>,
    sort_href: Option<&'a str>,
    sorted: Option<(&'a str, Order)>,
    toolbar: Markup,
    bulk: Option<(&'a str, Markup)>,
    footer: Markup,
    empty: Markup,
    stacked: bool,
    attrs: Attrs,
}

impl<'a> DataTable<'a> {
    /// `label` is the caption, read out but not shown. `id` is the root's, for patches.
    pub fn new(id: Id<'a>, label: Label<'a>) -> Self {
        Self {
            id,
            label,
            columns: Vec::new(),
            rows: Vec::new(),
            cells: Vec::new(),
            selected: Vec::new(),
            sort_href: None,
            sorted: None,
            toolbar: Markup::default(),
            bulk: None,
            footer: Markup::default(),
            empty: Markup::default(),
            stacked: false,
            attrs: Attrs::default(),
        }
    }

    /// Adds a column.
    pub fn column(mut self, column: impl Into<DataColumn<'a>>) -> Self {
        self.columns.push(column.into());
        self
    }

    /// Adds a row with one cell per column. `key` is submitted when it is selected, and
    /// `name` names it.
    ///
    /// # Panics
    /// If the number of cells is not the number of columns.
    pub fn row(
        mut self,
        key: &'a str,
        name: Label<'a>,
        cells: impl IntoIterator<Item = Markup>,
    ) -> Self {
        let before = self.cells.len();
        self.cells.extend(cells);
        let added = self.cells.len() - before;
        assert!(
            added > 0 && added == self.columns.len(),
            "data table `{}`: a row has {added} cells for {} columns; declare every \
             .column(..) before the first .row(..) and pass one cell per column",
            self.id.as_str(),
            self.columns.len()
        );
        self.rows.push((key, name));
        self
    }

    /// Where a sorted list is: `{sort}` becomes the column's key, with a `-` in front for
    /// descending.
    ///
    /// # Panics
    /// If `href` has no `{sort}`, so every link would go to the same place.
    pub fn sort_href(mut self, href: &'a str) -> Self {
        assert!(
            href.contains("{sort}"),
            "data table `{}`: put {{sort}} in the href, such as \"?sort={{sort}}\"",
            self.id.as_str()
        );
        self.sort_href = Some(href);
        self
    }

    /// How the rows are sorted now.
    pub fn sorted(mut self, key: &'a str, order: Order) -> Self {
        self.sorted = Some((key, order));
        self
    }

    /// What is above the table: a search field, filters, the action that adds a record.
    pub fn toolbar(mut self, toolbar: Markup) -> Self {
        self.toolbar = toolbar;
        self
    }

    /// Lets rows be selected. `actions` are submit buttons of a form that posts to `action`.
    pub fn bulk(mut self, action: &'a str, actions: Markup) -> Self {
        self.bulk = Some((action, actions));
        self
    }

    /// Selects the row with this key at first; call it for each.
    pub fn selected(mut self, key: &'a str) -> Self {
        self.selected.push(key);
        self
    }

    /// What is below the table, usually a `Pagination`.
    pub fn footer(mut self, footer: Markup) -> Self {
        self.footer = footer;
        self
    }

    /// What to show in place of the rows when there are none.
    pub fn empty(mut self, empty: Markup) -> Self {
        self.empty = empty;
        self
    }

    /// On a narrow screen each row is a block of labelled values, with no sideways scroll.
    /// The header is not shown there, so sorting and "select all" need the wide table.
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    fn header(&self, column: &DataColumn<'_>) -> Markup {
        let class = column.numeric.then_some("cn-numeric");
        let (Some(key), Some(href)) = (column.sort, self.sort_href) else {
            return html! { th scope="col" class=[class] { (column.title) } };
        };
        let order = self.sorted.filter(|s| s.0 == key).map(|s| s.1);
        let (says, icon, next) = match order {
            None => (None, UNSORTED, key.to_owned()),
            Some(Order::Ascending) => (Some("ascending"), UP, format!("-{key}")),
            Some(Order::Descending) => (Some("descending"), DOWN, key.to_owned()),
        };
        html! {
            th scope="col" class=[class] aria-sort=[says] {
                a class="cn-data-sort" href=(href.replace("{sort}", &next)) { (column.title) (icon) }
            }
        }
    }

    fn table(&self) -> Markup {
        let form = format!("{}-selection", self.id.as_str());
        let columns = self.columns.len();
        html! {
            table {
                caption class="cn-sr" { (self.label.0) }
                thead {
                    tr {
                        @if self.bulk.is_some() {
                            td class="cn-data-pick" {
                                label {
                                    input type="checkbox" class="cn-checkbox" data-cn-all
                                        aria-label="Select all rows on this page";
                                }
                            }
                        }
                        @for column in &self.columns { (self.header(column)) }
                    }
                }
                tbody {
                    @for ((key, name), cells) in self.rows.iter().zip(self.cells.chunks(columns)) {
                        tr {
                            @if self.bulk.is_some() {
                                td class="cn-data-pick" {
                                    label {
                                        input type="checkbox" class="cn-checkbox" name="selected"
                                            value=(key) form=(form) aria-label={ "Select " (name.0) }
                                            checked[self.selected.contains(key)];
                                    }
                                }
                            }
                            @for (at, (column, cell)) in self.columns.iter().zip(cells).enumerate() {
                                @let class = column.numeric.then_some("cn-numeric");
                                @if at == 0 {
                                    th scope="row" class=[class] { (cell) }
                                } @else if column.title.is_empty() {
                                    td class="cn-table-act" { (cell) }
                                } @else {
                                    td class=[class] data-label=[self.stacked.then_some(column.title)] { (cell) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Attributes for DataTable<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for DataTable<'_> {
    /// # Panics
    /// If a column can be sorted and there is no `sort_href` for its link.
    fn render_to(&self, out: &mut String) {
        assert!(
            self.sort_href.is_some() || self.columns.iter().all(|c| c.sort.is_none()),
            "data table `{}`: a column can be sorted; say where with .sort_href(\"?sort={{sort}}\")",
            self.id.as_str()
        );
        Tag::open(out, "div")
            .attr("data-ui", "data-table")
            .attr("id", self.id.as_str())
            .finish(&["cn-data"], &self.attrs);
        let toolbar = !self.toolbar.0.is_empty();
        html! {
            @if toolbar || self.bulk.is_some() {
                div class="cn-data-top" {
                    div class="cn-data-tools" {
                        @if toolbar { (self.toolbar) } @else { span class="cn-data-note" { "Select rows to act on them." } }
                    }
                    @if let Some((action, actions)) = &self.bulk {
                        form id={ (self.id.as_str()) "-selection" } class="cn-data-bulk" method="post" action=(action) {
                            span class="cn-data-count" role="status" {}
                            (actions)
                            (Button::new("Clear").variant(Variant::Ghost).size(Size::Small).attr("data-cn-none", ""))
                        }
                    }
                }
            }
            div class="cn-data-frame" {
                @if self.rows.is_empty() && !self.empty.0.is_empty() {
                    (self.empty)
                } @else {
                    div class={ "cn-table" @if self.stacked { " cn-table-stacked" } } role="region" aria-label=(self.label.0) tabindex="0" { (self.table()) }
                }
            }
            (self.footer)
        }
        .render_to(out);
        out.push_str("</div>");
    }
}
