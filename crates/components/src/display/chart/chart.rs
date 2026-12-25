//! Charts drawn as SVG on the server: a line with its area, or bars.
//!
//! ## Use when
//! - Showing how a number went over time: requests, load, response times as an
//!   [`AreaChart`]; volume for each minute or day as a [`BarChart`].
//!
//! ## Use instead
//! - How full something is now: use [`Meter`](super::meter::Meter).
//! - Which days had an outage: use [`UptimeBar`](super::uptime_bar::UptimeBar).
//! - Exact values people compare: use [`Table`](super::table::Table).
//!
//! ## Accessibility
//! - The drawing is named by its [`Label`] with the number of points and the lowest and
//!   highest value.
//! - A table only screen readers see holds every number, gap and marked point.
//! - Marked points are lines and highlighted bars are underlined, so neither is colour
//!   alone.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::chart::AreaChart;
//! use maud::Render;
//!
//! // `None` is a gap: nothing was measured then.
//! let requests = AreaChart::new(Label("Requests"), [Some(22.0), None, Some(41.0)])
//!     .x_label("yesterday")
//!     .x_label("now")
//!     .mark(2);
//! assert!(requests.render().into_string().contains("lowest 22, highest 41"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::chart::BarChart;
//! use maud::Render;
//!
//! let errors = BarChart::new(Label("Log lines per minute"), [12.0, 61.0, 15.0]).hot(1);
//! assert!(errors.render().into_string().contains("<table"));
//! ```

use std::fmt::Write as _;

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render, html};

/// Width of a drawing; it is stretched to the room there is.
const WIDTH: f64 = 1000.0;
/// Fewer bars than this are not made wider.
const FEWEST_SLOTS: usize = 12;

/// The values of one chart and what is said about them.
#[derive(Debug, Clone)]
struct Series<'a> {
    label: Label<'a>,
    values: Vec<Option<f64>>,
    max: Option<f64>,
    unit: &'a str,
    x_labels: Vec<&'a str>,
    height: u16,
}

impl<'a> Series<'a> {
    fn new<V: Into<Option<f64>>>(
        label: Label<'a>,
        values: impl IntoIterator<Item = V>,
        height: u16,
    ) -> Self {
        // What is not a number is a gap, and nothing goes below the baseline.
        let values = values
            .into_iter()
            .map(|v| v.into().filter(|v| v.is_finite()).map(|v| v.max(0.0)))
            .collect();
        Self {
            label,
            values,
            max: None,
            unit: "",
            x_labels: Vec::new(),
            height,
        }
    }

    fn highest(&self) -> Option<f64> {
        self.values.iter().flatten().copied().reduce(f64::max)
    }

    /// The top of the drawing: as asked, else a little over the highest value.
    fn top(&self) -> f64 {
        self.max
            .filter(|max| max.is_finite() && *max > 0.0)
            .or_else(|| {
                let highest = self.highest().filter(|h| *h > 0.0)?;
                Some((highest * 1.15).min(f64::MAX))
            })
            .unwrap_or(1.0)
    }

    fn figure(&self, value: f64) -> String {
        // Beyond this there are no decimals to drop, and multiplying could overflow.
        let value = if value < 1e15 {
            (value * 100.0).round() / 100.0
        } else {
            value
        };
        match self.unit {
            "" => value.to_string(),
            unit => format!("{value} {unit}"),
        }
    }

    fn summary(&self) -> String {
        let mut text = String::from(self.label.0);
        let lowest = self.values.iter().flatten().copied().reduce(f64::min);
        let gaps = self.values.iter().filter(|v| v.is_none()).count();
        // Writing into a String cannot fail.
        let _ = write!(text, ". {} points", self.values.len());
        if let (Some(lowest), Some(highest)) = (lowest, self.highest()) {
            let _ = write!(
                text,
                ", lowest {}, highest {}",
                self.figure(lowest),
                self.figure(highest)
            );
        }
        if gaps > 0 {
            let _ = write!(text, ", {gaps} without data");
        }
        if !self.x_labels.is_empty() {
            let _ = write!(text, ". Along the bottom: {}", self.x_labels.join(", "));
        }
        text.push('.');
        text
    }

    /// The drawing, or words when there is nothing to draw, with the labels and the table.
    fn render(
        &self,
        out: &mut String,
        attrs: &Attrs,
        note: (&str, &[usize]),
        shapes: impl FnOnce() -> Markup,
    ) {
        let summary = self.summary();
        let (note, marked) = note;
        Tag::open(out, "div")
            .attr("data-ui", "chart")
            .finish(&["cn-chart"], attrs);
        html! {
            @if self.highest().is_none() {
                div class="cn-chart-empty" role="img" aria-label=(summary) { "No data" }
            } @else {
                svg class="cn-chart-plot" viewBox={ "0 0 " (WIDTH) " " (self.height) }
                    height=(self.height) preserveAspectRatio="none" role="img" aria-label=(summary) {
                    (shapes())
                }
            }
            @if !self.x_labels.is_empty() {
                div class="cn-chart-labels" aria-hidden="true" {
                    @for label in &self.x_labels { span { (label) } }
                }
            }
            @if !self.values.is_empty() {
                div class="cn-sr" {
                    table {
                        caption { (self.label.0) }
                        thead { tr { th scope="col" { "Point" } th scope="col" { "Value" } } }
                        tbody {
                            @for (at, value) in self.values.iter().enumerate() {
                                tr {
                                    th scope="row" { (at + 1) }
                                    td {
                                        @match value {
                                            Some(value) => (self.figure(*value)),
                                            None => "no data",
                                        }
                                        @if marked.contains(&at) { ", " (note) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        .render_to(out);
        out.push_str("</div>");
    }
}

/// Setters both charts share.
macro_rules! series_setters {
    () => {
        /// The top of the chart; without it a little over the highest value. Larger values
        /// stop there.
        pub fn max(mut self, max: f64) -> Self {
            self.series.max = Some(max);
            self
        }

        /// The unit said after each number.
        pub fn unit(mut self, unit: &'a str) -> Self {
            self.series.unit = unit;
            self
        }

        /// Adds a word under the chart; they are spread out evenly.
        pub fn x_label(mut self, label: &'a str) -> Self {
            self.series.x_labels.push(label);
            self
        }

        /// The height in pixels, from 40 to 600.
        pub fn height(mut self, height: u16) -> Self {
            self.series.height = height.clamp(40, 600);
            self
        }
    };
}

/// One line over time with the area under it. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct AreaChart<'a> {
    series: Series<'a>,
    marks: Vec<usize>,
    attrs: Attrs,
}

impl<'a> AreaChart<'a> {
    series_setters!();

    /// Values evenly spaced in time, oldest first; `None` is a gap.
    pub fn new<V: Into<Option<f64>>>(
        label: Label<'a>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            series: Series::new(label, values, 150),
            marks: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Draws a line across the chart at this point, counted from 0: a deploy, say.
    pub fn mark(mut self, point: usize) -> Self {
        self.marks.push(point);
        self
    }

    fn shapes(&self) -> Markup {
        let series = &self.series;
        let height = f64::from(series.height);
        let top = series.top();
        let count = series.values.len();
        let x = |at: usize| {
            if count > 1 {
                at as f64 * WIDTH / (count - 1) as f64
            } else {
                WIDTH / 2.0
            }
        };
        let y = |value: f64| height - 2.0 - (value / top).min(1.0) * (height - 5.0);
        let mut line = String::new();
        let mut area = String::new();
        let mut dots = String::new();
        // Each run of values without a gap is drawn on its own.
        let mut at = 0;
        while at < count {
            if series.values[at].is_none() {
                at += 1;
                continue;
            }
            let first = at;
            while let Some(&Some(value)) = series.values.get(at) {
                let command = if at == first { 'M' } else { 'L' };
                let _ = write!(line, "{command}{:.1} {:.1}", x(at), y(value));
                let _ = write!(area, "{command}{:.1} {:.1}", x(at), y(value));
                at += 1;
            }
            if at - first == 1 {
                // A line of no length with a round cap is a dot.
                let value = series.values[first].unwrap_or_default();
                let _ = write!(dots, "M{:.1} {:.1}h0", x(first), y(value));
            }
            let _ = write!(area, "V{height}H{:.1}Z", x(first));
        }
        html! {
            path class="cn-chart-grid" d={ "M0 1H" (WIDTH) "M0 " (height / 2.0) "H" (WIDTH) "M0 " (height - 0.5) "H" (WIDTH) } {}
            path class="cn-chart-area" d=(area) {}
            path class="cn-chart-line" d=(line) {}
            path class="cn-chart-dot" d=(dots) {}
            @for &point in &self.marks {
                @if point < count {
                    path class="cn-chart-mark" d={ "M" (x(point)) " 0V" (height) } {}
                }
            }
        }
    }
}

/// A bar for each value. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct BarChart<'a> {
    series: Series<'a>,
    hot: Vec<usize>,
    attrs: Attrs,
}

impl<'a> BarChart<'a> {
    series_setters!();

    /// Values evenly spaced in time, oldest first; `None` is a gap.
    pub fn new<V: Into<Option<f64>>>(
        label: Label<'a>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            series: Series::new(label, values, 96),
            hot: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Highlights the bar at this point, counted from 0: an error spike, say.
    pub fn hot(mut self, point: usize) -> Self {
        self.hot.push(point);
        self
    }

    fn shapes(&self) -> Markup {
        let series = &self.series;
        let height = f64::from(series.height);
        let top = series.top();
        let slot = WIDTH / series.values.len().max(FEWEST_SLOTS) as f64;
        let left = (WIDTH - slot * series.values.len() as f64) / 2.0;
        // Room under the bars for the line that marks a highlighted one.
        let base = height - 5.0;
        let mut bars = String::new();
        let mut hot = String::new();
        let mut under = String::new();
        for (at, value) in series.values.iter().enumerate() {
            let x = left + at as f64 * slot + slot * 0.1;
            let width = slot * 0.8;
            let marked = self.hot.contains(&at);
            if marked {
                let _ = write!(under, "M{x:.2} {}h{width:.2}v3h-{width:.2}Z", height - 3.0);
            }
            let Some(value) = *value else { continue };
            // Zero still shows a sliver, which tells it from a gap.
            let tall = ((value / top).min(1.0) * base).max(2.0);
            let path = if marked { &mut hot } else { &mut bars };
            let _ = write!(
                path,
                "M{x:.2} {:.1}h{width:.2}v{tall:.1}h-{width:.2}Z",
                base - tall
            );
        }
        html! {
            path class="cn-chart-bar" d=(bars) {}
            path class="cn-chart-hot" d=(hot) {}
            path class="cn-chart-hot" d=(under) {}
        }
    }
}

impl Attributes for AreaChart<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Attributes for BarChart<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for AreaChart<'_> {
    fn render_to(&self, out: &mut String) {
        self.series
            .render(out, &self.attrs, ("marked", &self.marks), || self.shapes());
    }
}

impl Render for BarChart<'_> {
    fn render_to(&self, out: &mut String) {
        self.series
            .render(out, &self.attrs, ("highlighted", &self.hot), || {
                self.shapes()
            });
    }
}
