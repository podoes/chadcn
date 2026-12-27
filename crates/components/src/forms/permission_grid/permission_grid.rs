//! What a role may do: a row for each thing, a column for each action, a tick where they meet.
//!
//! ## Use when
//! - The same few actions are allowed or not on each of many things.
//!
//! ## Use instead
//! - Options that do not share actions: use
//!   [`CheckboxGroup`](super::checkbox_group::CheckboxGroup).
//! - Values that are only read: use [`Table`](super::table::Table).
//!
//! ## Accessibility
//! - It cannot be built without a [`Label`]: it is the caption of a real table.
//! - Give each [`Checkbox`](super::choice::Checkbox) a label that says both, such as "Delete
//!   servers". It is read, not shown, and the whole cell can be pressed.
//! - The first row ticks a whole column. Its ticks are mixed while some are on, are not sent,
//!   and are not shown without script.
//! - It stays a grid on a phone, where two to five actions fit.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::{choice::Checkbox, permission_grid::PermissionGrid};
//! use maud::Render;
//!
//! let grid = PermissionGrid::new(Label("Permissions"))
//!     .action("View")
//!     .action("Delete")
//!     .row("Servers", [
//!         Some(Checkbox::new(Label("View servers"), "read_server").checked(true)),
//!         Some(Checkbox::new(Label("Delete servers"), "delete_server")),
//!     ])
//!     .row("Audit log", [Some(Checkbox::new(Label("View the audit log"), "read_audit")), None]);
//! assert!(grid.render().into_string().contains("<th scope=\"row\">Servers</th>"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::{choice::Checkbox, permission_grid::PermissionGrid};
//! use maud::Render;
//!
//! // A built-in role is shown, not changed.
//! let viewer = PermissionGrid::new(Label("What a viewer may do")).action("View").row(
//!     "Projects",
//!     [Some(Checkbox::new(Label("View projects"), "read_project").checked(true).disabled(true))],
//! );
//! assert!(viewer.render().into_string().contains("disabled"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render};

/// Ticks by thing and action, for a [`Card`](super::card::Card). Attributes go on its root. The header is kept in sight below
/// `--cn-sticky-top`, the height of a header above it that is sticky too.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct PermissionGrid<'a> {
    label: Label<'a>,
    actions: Vec<&'a str>,
    rows: Vec<(&'a str, Vec<Option<Markup>>)>,
    attrs: Attrs,
}

impl<'a> PermissionGrid<'a> {
    /// A grid without actions or rows.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            actions: Vec::new(),
            rows: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Adds a column.
    pub fn action(mut self, action: &'a str) -> Self {
        self.actions.push(action);
        self
    }

    /// Adds a thing and a [`Checkbox`](super::choice::Checkbox) for each action, in order; `None` where the action does not
    /// exist.
    pub fn row(
        mut self,
        name: &'a str,
        ticks: impl IntoIterator<Item = Option<impl Render>>,
    ) -> Self {
        let ticks = ticks.into_iter().map(|tick| tick.map(|t| t.render()));
        self.rows.push((name, ticks.collect()));
        self
    }
}

impl Attributes for PermissionGrid<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for PermissionGrid<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "permission-grid")
            .finish(&["cn-perm"], &self.attrs);
        out.push_str("<table><caption class=\"cn-sr\">");
        self.label.0.render_to(out);
        out.push_str("</caption><thead><tr><td></td>");
        for action in &self.actions {
            out.push_str("<th scope=\"col\">");
            action.render_to(out);
            out.push_str("</th>");
        }
        out.push_str("</tr></thead><tbody>");
        if self.rows.len() > 1 {
            out.push_str("<tr class=\"cn-perm-all\"><th scope=\"row\">All</th>");
            for action in &self.actions {
                out.push_str("<td><label>");
                Tag::open(out, "input")
                    .attr("type", "checkbox")
                    .attr("aria-label", format_args!("{action}: all"))
                    .attr("autocomplete", "off")
                    .flag("data-cn-all", true)
                    .finish(&["cn-checkbox"], &Attrs::default());
                out.push_str("</label></td>");
            }
            out.push_str("</tr>");
        }
        for (name, ticks) in &self.rows {
            out.push_str("<tr><th scope=\"row\">");
            name.render_to(out);
            out.push_str("</th>");
            for tick in ticks {
                if let Some(tick) = tick {
                    out.push_str("<td>");
                    tick.render_to(out);
                } else {
                    out.push_str("<td class=\"cn-perm-none\"><span aria-hidden=\"true\">–</span>");
                }
                out.push_str("</td>");
            }
            out.push_str("</tr>");
        }
        out.push_str("</tbody></table></div>");
    }
}
