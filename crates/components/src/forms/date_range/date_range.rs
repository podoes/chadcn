//! The start and end date of a period: a calendar with named periods beside it, or typed.
//!
//! ## Use when
//! - A report, a chart or a list covers any period: the last 7 days, or 3 to 18 March.
//!
//! ## Use instead
//! - Only a few fixed periods: use [`Segmented`](super::choice::Segmented).
//! - One date: use [`DateInput`](super::date_picker::DateInput).
//!
//! ## Accessibility
//! - Both ends are native date inputs, under the calendar, so a range can always be typed.
//!   Without script they are all there is, and the form still submits.
//! - In the calendar the arrow keys move by a day and a week, Page Up and Page Down by a
//!   month, and Enter picks the start and then the end. Each step is announced.
//! - Every day is a button named by its full date.
//!
//! ## Periods
//! The server works out the dates of a period, in the time zone it counts days in, and
//! passes them to [`DateRange::preset`].
//!
//! ## Listening
//! A finished range fires one bubbling `change` event, after both inputs have their value.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::date_range::DateRange;
//! use maud::Render;
//!
//! let period = DateRange::new(Label("Period"), "from", "to")
//!     .value("2026-03-09", "2026-03-15")
//!     .preset("Last 7 days", "2026-03-09", "2026-03-15")
//!     .preset("This month", "2026-03-01", "2026-03-31")
//!     .attr("data-on:change", "@get('/report', {contentType: 'form'})");
//! assert!(period.render().into_string().contains("9 Mar – 15 Mar 2026"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::date_range::DateRange;
//! use maud::Render;
//!
//! let stay = DateRange::new(Label("Maintenance"), "start", "end")
//!     .min("2026-03-10")
//!     .signals("start", "end")
//!     .required();
//! assert!(stay.render().into_string().contains("data-bind=\"start\""));
//! ```

use chadcn::{Attributes, Attrs, Icon, Label, Tag};
use maud::Render;

use super::button::{Button, Variant};
use super::field::Frame;
use super::icon;

const CALENDAR: Icon = Icon::new(
    r#"<path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/>"#,
);

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A labelled range of days. Attributes go on the `<fieldset>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct DateRange<'a> {
    frame: Frame<'a>,
    to: &'a str,
    value: Option<(&'a str, &'a str)>,
    min: Option<&'a str>,
    max: Option<&'a str>,
    presets: Vec<(&'a str, &'a str, &'a str)>,
    signals: Option<(&'a str, &'a str)>,
    placeholder: &'a str,
    attrs: Attrs,
}

impl<'a> DateRange<'a> {
    /// An empty range submitted as `from` and `to`, each in the form `YYYY-MM-DD`. Both
    /// names are ids too.
    pub fn new(label: Label<'a>, from: &'a str, to: &'a str) -> Self {
        Self {
            frame: Frame::new(label, from),
            to,
            value: None,
            min: None,
            max: None,
            presets: Vec::new(),
            signals: None,
            placeholder: "Choose dates",
            attrs: Attrs::default(),
        }
    }

    /// The first and the last day it starts with, as `YYYY-MM-DD`; `""` leaves that end
    /// open.
    pub fn value(mut self, from: &'a str, to: &'a str) -> Self {
        self.value = Some((from, to));
        self
    }

    /// The first day that can be picked, as `YYYY-MM-DD`.
    pub fn min(mut self, min: &'a str) -> Self {
        self.min = Some(min);
        self
    }

    /// The last day that can be picked, as `YYYY-MM-DD`.
    pub fn max(mut self, max: &'a str) -> Self {
        self.max = Some(max);
        self
    }

    /// Adds a named period that is picked with one press, as `YYYY-MM-DD`.
    pub fn preset(mut self, name: &'a str, from: &'a str, to: &'a str) -> Self {
        self.presets.push((name, from, to));
        self
    }

    /// The Datastar signals the two ends are bound to.
    pub fn signals(mut self, from: &'a str, to: &'a str) -> Self {
        self.signals = Some((from, to));
        self
    }

    /// What the button says while there is no range.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Muted text under the control. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }

    /// The error the server found; `None` when the value is fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// The form cannot be sent without it.
    pub fn required(mut self) -> Self {
        self.frame.required = true;
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    /// One end as a native input.
    fn end(
        &self,
        out: &mut String,
        label: &str,
        name: &str,
        end: fn((&'a str, &'a str)) -> &'a str,
    ) {
        out.push_str("<div class=\"cn-range-end\">");
        Tag::open(out, "label")
            .attr("for", name)
            .finish(&["cn-label"], &Attrs::default());
        label.render_to(out);
        out.push_str("</label>");
        Tag::open(out, "input")
            .attr("id", name)
            .attr("name", name)
            .attr("type", "date")
            .maybe("value", self.value.map(end))
            .maybe("min", self.min)
            .maybe("max", self.max)
            .maybe("aria-invalid", self.frame.invalid())
            .maybe("data-bind", self.signals.map(end))
            .flag("required", self.frame.required)
            .finish(&["cn-input", "cn-date"], &Attrs::default());
        out.push_str("</div>");
    }
}

impl Attributes for DateRange<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

/// `9 Mar – 15 Mar 2026`, or `From 9 Mar 2026` while one end is open, as the script writes
/// it too; `None` without a date.
fn summary((from, to): (&str, &str)) -> Option<String> {
    let parts = |iso: &str| {
        let mut parts = iso.splitn(3, '-').map(str::parse::<usize>);
        let (year, month, day) = (
            parts.next()?.ok()?,
            parts.next()?.ok()?,
            parts.next()?.ok()?,
        );
        Some((year, *MONTHS.get(month.checked_sub(1)?)?, day))
    };
    let full = |(year, month, day)| format!("{day} {month} {year}");
    match (parts(from), parts(to)) {
        (None, None) => None,
        (Some(start), None) => Some(format!("From {}", full(start))),
        (None, Some(end)) => Some(format!("Until {}", full(end))),
        (Some(start), Some(end)) if start == end => Some(full(end)),
        (Some(start), Some(end)) if start.0 == end.0 => {
            Some(format!("{} {} – {}", start.2, start.1, full(end)))
        }
        (Some(start), Some(end)) => Some(format!("{} – {}", full(start), full(end))),
    }
}

impl Render for DateRange<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let id = frame.name;
        Tag::open(out, "fieldset")
            .attr("data-ui", "date-range")
            .maybe("aria-describedby", frame.described_by())
            .flag("disabled", frame.disabled)
            .finish(&["cn-field", "cn-fieldset"], &self.attrs);
        Tag::open(out, "legend")
            .attr("id", format_args!("{id}-legend"))
            .finish(&["cn-label"], &Attrs::default());
        frame.label.0.render_to(out);
        out.push_str("</legend>");
        let range = self.value.and_then(summary);
        Tag::open(out, "button")
            .attr("type", "button")
            .attr("id", format_args!("{id}-trigger"))
            .attr("popovertarget", format_args!("{id}-panel"))
            .attr("aria-haspopup", "dialog")
            .attr("aria-labelledby", format_args!("{id}-legend {id}-range"))
            .maybe("aria-describedby", frame.described_by())
            .flag("data-cn-invalid", frame.error.is_some())
            .finish(&["cn-input", "cn-range-trigger"], &Attrs::default());
        CALENDAR.render_to(out);
        Tag::open(out, "span")
            .attr("id", format_args!("{id}-range"))
            .attr("data-cn-empty", self.placeholder)
            .finish(
                &[if range.is_some() { "" } else { "cn-range-none" }],
                &Attrs::default(),
            );
        range.as_deref().unwrap_or(self.placeholder).render_to(out);
        out.push_str("</span>");
        icon::CHEVRON_DOWN.render_to(out);
        out.push_str("</button>");

        Tag::open(out, "div")
            .attr("id", format_args!("{id}-panel"))
            .attr("popover", "auto")
            .attr("role", "dialog")
            .attr("aria-labelledby", format_args!("{id}-legend"))
            .attr("data-cn-anchored", "start")
            .finish(&["cn-range-panel"], &Attrs::default());
        if !self.presets.is_empty() {
            out.push_str("<div role=\"group\" aria-label=\"Periods\" class=\"cn-range-presets\">");
            for (name, from, to) in &self.presets {
                Tag::open(out, "button")
                    .attr("type", "button")
                    .attr("data-cn-from", from)
                    .attr("data-cn-to", to)
                    .attr("aria-pressed", self.value == Some((from, to)))
                    .finish(&["cn-range-preset"], &Attrs::default());
                name.render_to(out);
                out.push_str("</button>");
            }
            out.push_str("</div>");
        }
        out.push_str("<div class=\"cn-range-main\"><div class=\"cn-range-months\">");
        for (by, label, arrow) in [
            (-1, "Previous month", icon::CHEVRON_LEFT),
            (1, "Next month", icon::CHEVRON_RIGHT),
        ] {
            Tag::open(out, "button")
                .attr("type", "button")
                .attr("data-cn-turn", by)
                .attr("aria-label", label)
                .finish(&["cn-cal-nav"], &Attrs::default());
            arrow.render_to(out);
            out.push_str("</button>");
        }
        out.push_str(
            "<div class=\"cn-range-month\"></div><div class=\"cn-range-month\"></div></div>\
             <div class=\"cn-range-ends\">",
        );
        self.end(out, "From", frame.name, |ends| ends.0);
        self.end(out, "To", self.to, |ends| ends.1);
        if !frame.required {
            Button::new("Clear")
                .variant(Variant::Ghost)
                .attr("data-cn-clear", "")
                .render_to(out);
        }
        out.push_str("</div></div><span class=\"cn-sr\" role=\"status\"></span></div>");
        frame.messages(out);
        out.push_str("</fieldset>");
    }
}
