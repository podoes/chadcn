//! One number with a label and an optional note, in its own card, alone or in a strip.
//!
//! ## Use when
//! - One big number with a label is the answer: how many happened today, services
//!   running, total requests.
//!
//! ## Use instead
//! - Usage against a limit: use [`Meter`](super::meter::Meter).
//! - How a number changed over time: use [`AreaChart`](super::chart::AreaChart).
//! - Several facts about one thing: use [`KeyValue`](super::key_value::KeyValue).
//!
//! ## Accessibility
//! - The label and the number are a term and its description, read together.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::stat::Stat;
//! use maud::Render;
//!
//! let services = Stat::new(Label("Services"), "6").note("5 up, 1 failing");
//! assert!(services.render().into_string().contains("<dt"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::stat::{Stat, StatStrip};
//! use maud::Render;
//!
//! let strip = StatStrip::new()
//!     .stat(Stat::new(Label("Deploys today"), "14"))
//!     .stat(Stat::new(Label("Memory"), "3.1 GB").note("of 8 GB"));
//! assert_eq!(strip.render().into_string().matches("<dl").count(), 2);
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

/// One number. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Stat<'a> {
    label: Label<'a>,
    value: &'a str,
    note: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> Stat<'a> {
    /// What is counted and the number, already formatted.
    pub fn new(label: Label<'a>, value: &'a str) -> Self {
        Self {
            label,
            value,
            note: None,
            attrs: Attrs::default(),
        }
    }

    /// Small print under the number.
    pub fn note(mut self, note: &'a str) -> Self {
        self.note = Some(note);
        self
    }
}

impl Attributes for Stat<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Stat<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "dl")
            .attr("data-ui", "stat")
            .finish(&["cn-card", "cn-stat"], &self.attrs);
        out.push_str("<dt class=\"cn-stat-label\">");
        self.label.0.render_to(out);
        out.push_str("</dt><dd class=\"cn-stat-value\">");
        self.value.render_to(out);
        out.push_str("</dd>");
        if let Some(note) = self.note {
            out.push_str("<dd class=\"cn-stat-note\">");
            note.render_to(out);
            out.push_str("</dd>");
        }
        out.push_str("</dl>");
    }
}

/// Stats side by side, wrapping when there is no room. Attributes go on its root.
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct StatStrip<'a> {
    stats: Vec<Stat<'a>>,
    attrs: Attrs,
}

impl<'a> StatStrip<'a> {
    /// An empty strip.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a number.
    pub fn stat(mut self, stat: Stat<'a>) -> Self {
        self.stats.push(stat);
        self
    }
}

impl Attributes for StatStrip<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for StatStrip<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "stat-strip")
            .finish(&["cn-stat-strip"], &self.attrs);
        for stat in &self.stats {
            stat.render_to(out);
        }
        out.push_str("</div>");
    }
}
