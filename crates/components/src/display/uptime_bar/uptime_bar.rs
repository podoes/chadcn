//! A strip with one block for each day of a period, showing which days had trouble.
//!
//! ## Use when
//! - Showing how reliable something was over weeks: the uptime history of a site or a
//!   server.
//!
//! ## Use instead
//! - The state right now: use [`Badge`](super::badge::Badge).
//! - A measured number over time: use [`AreaChart`](super::chart::AreaChart).
//!
//! ## Accessibility
//! - A picture named by its [`Label`] and the number of days up, degraded, down and
//!   without data.
//! - Bad days are shorter as well as another colour.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::uptime_bar::{Day, UptimeBar};
//! use maud::Render;
//!
//! let days = UptimeBar::new(Label("api.chiko.dev, last 3 days"))
//!     .days([Day::Up, Day::Down, Day::Up]);
//! assert!(days.render().into_string().contains("2 up, 0 degraded, 1 down"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::uptime_bar::{Day, UptimeBar};
//! use maud::Render;
//!
//! let new = UptimeBar::new(Label("New server"))
//!     .titled_day(Day::Degraded, "3 March: 97.2%")
//!     .range("60 days ago", "today");
//! assert!(new.render().into_string().contains("3 March: 97.2%"));
//! ```

use std::fmt::Write as _;

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Render, html};

/// How one day went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    /// No trouble.
    Up,
    /// Slow or partly failing.
    Degraded,
    /// Down for part of the day or all of it.
    Down,
    /// Nothing was measured.
    NoData,
}

/// Width of a day in the drawing; the block leaves a gap.
const STEP: usize = 10;
/// Fewer days than this stay narrow, at the recent end.
const NARROWEST: usize = 30;

/// One block for each day, oldest first. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct UptimeBar<'a> {
    label: Label<'a>,
    days: Vec<(Day, Option<String>)>,
    range: Option<(&'a str, &'a str)>,
    attrs: Attrs,
}

impl<'a> UptimeBar<'a> {
    /// No days yet. The label says what was watched and for how long.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            days: Vec::new(),
            range: None,
            attrs: Attrs::default(),
        }
    }

    /// Adds the next day.
    pub fn day(mut self, day: Day) -> Self {
        self.days.push((day, None));
        self
    }

    /// Adds the next day with what pointing at it shows, such as "3 March: 97.2%".
    pub fn titled_day(mut self, day: Day, title: impl Into<String>) -> Self {
        self.days.push((day, Some(title.into())));
        self
    }

    /// Adds many days.
    pub fn days(mut self, days: impl IntoIterator<Item = Day>) -> Self {
        self.days.extend(days.into_iter().map(|day| (day, None)));
        self
    }

    /// Words under the two ends, such as "60 days ago" and "today".
    pub fn range(mut self, first: &'a str, last: &'a str) -> Self {
        self.range = Some((first, last));
        self
    }
}

impl Attributes for UptimeBar<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for UptimeBar<'_> {
    fn render_to(&self, out: &mut String) {
        let count = |day| self.days.iter().filter(|(d, _)| *d == day).count();
        let mut summary = String::from(self.label.0);
        // Writing into a String cannot fail.
        let _ = write!(
            summary,
            ". {} days: {} up, {} degraded, {} down, {} without data.",
            self.days.len(),
            count(Day::Up),
            count(Day::Degraded),
            count(Day::Down),
            count(Day::NoData),
        );
        let slots = self.days.len().max(NARROWEST);
        let first = slots - self.days.len();
        // Among very many days a bad one would be thinner than a pixel.
        let bad = (slots * STEP / 200).max(7);
        Tag::open(out, "div")
            .attr("data-ui", "uptime-bar")
            .finish(&["cn-uptime"], &self.attrs);
        html! {
            svg class="cn-uptime-days" viewBox={ "0 0 " (slots * STEP) " 32" }
                preserveAspectRatio="none" role="img" aria-label=(summary) {
                @for (at, (day, title)) in self.days.iter().enumerate() {
                    @let (class, height) = match day {
                        Day::Up => ("cn-uptime-up", 32),
                        Day::Degraded => ("cn-uptime-degraded", 23),
                        Day::Down => ("cn-uptime-down", 14),
                        Day::NoData => ("cn-uptime-none", 5),
                    };
                    @let width = if matches!(day, Day::Degraded | Day::Down) { bad } else { 7 };
                    rect class=(class) x=((first + at) * STEP) y=(32 - height) width=(width) height=(height) {
                        @if let Some(title) = title { title { (title) } }
                    }
                }
            }
            @if let Some((from, to)) = self.range {
                div class="cn-uptime-range" { span { (from) } span { (to) } }
            }
        }
        .render_to(out);
        out.push_str("</div>");
    }
}
