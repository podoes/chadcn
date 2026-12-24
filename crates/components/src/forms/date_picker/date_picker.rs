//! Dates: the native date input, and a day picker for when only some days can be chosen.
//!
//! ## Use when
//! - `DateInput` for any date, or a date between two others: a birthday, an expiry.
//! - `DayPicker` when only certain days make sense, such as the days with a backup to
//!   restore or with logs to read. A native date input cannot grey out single days.
//!
//! ## Use instead
//! - A few named periods such as the last hour or week: use
//!   [`Segmented`](super::choice::Segmented).
//!
//! ## Accessibility
//! - Neither can be built without a [`Label`].
//! - `DateInput` is the platform's control, with its keyboard and calendar; its week
//!   starts where the reader's locale says.
//! - The days of a `DayPicker` are radio buttons named by the full date. Arrow keys move
//!   by a day and by a week, past days that cannot be picked and into other months.
//! - Without script every month with a pickable day is shown and the form still submits.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::date_picker::DateInput;
//! use maud::Render;
//!
//! let expires = DateInput::new(Label("Expires on"), "expires")
//!     .min("2026-12-24")
//!     .flag("data-bind:expires");
//! assert!(expires.render().into_string().contains("type=\"date\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::date_picker::DayPicker;
//! use maud::Render;
//!
//! let restore = DayPicker::new(Label("Restore the backup of"), "day")
//!     .day("2026-12-20")
//!     .day("2026-12-21")
//!     .selected("2026-12-21");
//! assert!(restore.render().into_string().contains("aria-label=\"21 December 2026\""));
//! ```

use std::fmt::Write as _;

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;
use super::icon;

/// A native date input. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct DateInput<'a> {
    frame: Frame<'a>,
    value: Option<&'a str>,
    min: Option<&'a str>,
    max: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> DateInput<'a> {
    /// An empty date submitted as `name`, in the form `YYYY-MM-DD`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            value: None,
            min: None,
            max: None,
            attrs: Attrs::default(),
        }
    }

    /// The date it starts with, as `YYYY-MM-DD`.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// The first date that can be picked, as `YYYY-MM-DD`.
    pub fn min(mut self, min: &'a str) -> Self {
        self.min = Some(min);
        self
    }

    /// The last date that can be picked, as `YYYY-MM-DD`.
    pub fn max(mut self, max: &'a str) -> Self {
        self.max = Some(max);
        self
    }

    /// The control's id, when the name is not unique on the page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.frame.id = Some(id);
        self
    }

    /// Muted text under the control.
    pub fn help(mut self, help: &'a str) -> Self {
        self.frame.help = Some(help);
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
}

impl Attributes for DateInput<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for DateInput<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        frame.render(out, "date", |out| {
            Tag::open(out, "input")
                .attr("id", frame.id())
                .attr("name", frame.name)
                .attr("type", "date")
                .maybe("value", self.value)
                .maybe("min", self.min)
                .maybe("max", self.max)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input", "cn-date"], &self.attrs);
        });
    }
}

/// A month calendar in which only the given days can be picked. Attributes go on every
/// radio input, so `data-bind` works.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct DayPicker<'a> {
    frame: Frame<'a>,
    days: Vec<&'a str>,
    selected: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> DayPicker<'a> {
    /// A picker without days yet, submitted as `name`, in the form `YYYY-MM-DD`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            days: Vec::new(),
            selected: None,
            attrs: Attrs::default(),
        }
    }

    /// Adds a day that can be picked, as `YYYY-MM-DD`, in any order.
    pub fn day(mut self, day: &'a str) -> Self {
        self.days.push(day);
        self
    }

    /// The day that is picked at first; its month is the one shown.
    pub fn selected(mut self, day: &'a str) -> Self {
        self.selected = Some(day);
        self
    }

    /// Muted text under the calendar.
    pub fn help(mut self, help: &'a str) -> Self {
        self.frame.help = Some(help);
        self
    }

    /// The error the server found; `None` when fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// One day must be picked.
    pub fn required(mut self) -> Self {
        self.frame.required = true;
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    /// One month as a table. `days` are its pickable days, sorted.
    fn month(&self, out: &mut String, days: &[(Month, u8, &str)]) {
        let Month { year, month } = days[0].0;
        let name = MONTHS[usize::from(month - 1)];
        out.push_str("<table class=\"cn-cal-grid\"><caption class=\"cn-sr\">");
        // Writing into a String cannot fail.
        let _ = write!(out, "{name} {year}</caption><thead><tr>");
        for day in WEEKDAYS {
            let _ = write!(out, "<th scope=\"col\" abbr=\"{day}\">{}</th>", &day[..2]);
        }
        out.push_str("</tr></thead><tbody><tr>");
        let lead = first_weekday(year, month);
        for _ in 0..lead {
            out.push_str("<td></td>");
        }
        let mut days = days.iter().peekable();
        for day in 1..=month_length(year, month) {
            if day > 1 && (lead + day - 1).is_multiple_of(7) {
                out.push_str("</tr><tr>");
            }
            out.push_str("<td>");
            if let Some(&(_, _, iso)) = days.next_if(|(_, d, _)| *d == day) {
                out.push_str("<label class=\"cn-day\">");
                Tag::open(out, "input")
                    .attr("type", "radio")
                    .attr("name", self.frame.name)
                    .attr("value", iso)
                    .attr("aria-label", format_args!("{day} {name} {year}"))
                    .maybe("aria-invalid", self.frame.invalid())
                    .flag("checked", self.selected == Some(iso))
                    .flag("required", self.frame.required)
                    .finish(&["cn-day-input"], &self.attrs);
                let _ = write!(out, "<span>{day}</span></label>");
            } else {
                let _ = write!(
                    out,
                    "<span class=\"cn-day-off\" aria-disabled=\"true\">{day}</span>"
                );
            }
            out.push_str("</td>");
        }
        out.push_str("</tr></tbody></table>");
    }
}

impl Attributes for DayPicker<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for DayPicker<'_> {
    /// # Panics
    /// If a day is not a date in the form `YYYY-MM-DD`.
    fn render_to(&self, out: &mut String) {
        let mut days: Vec<(Month, u8, &str)> = self
            .days
            .iter()
            .map(|iso| {
                let (month, day) = parse(iso).unwrap_or_else(|| {
                    panic!(
                        "DayPicker `{}`: `{iso}` is not a date; pass days as YYYY-MM-DD",
                        self.frame.name
                    )
                });
                (month, day, *iso)
            })
            .collect();
        days.sort_unstable();
        days.dedup();
        let months: Vec<&[(Month, u8, &str)]> = days.chunk_by(|a, b| a.0 == b.0).collect();
        // The picked day's month, or the newest.
        let shown = months
            .iter()
            .position(|m| m.iter().any(|d| self.selected == Some(d.2)))
            .unwrap_or(months.len().saturating_sub(1));

        Tag::open(out, "fieldset")
            .attr("data-ui", "day-picker")
            .maybe("aria-describedby", self.frame.described_by())
            .flag("disabled", self.frame.disabled)
            .finish(&["cn-field", "cn-fieldset"], &Attrs::default());
        out.push_str("<legend class=\"cn-label\">");
        self.frame.label.0.render_to(out);
        out.push_str("</legend><div class=\"cn-cal\">");
        if months.is_empty() {
            out.push_str("<p class=\"cn-help\">No day can be picked.</p>");
        }
        for (at, month) in months.iter().enumerate() {
            Tag::open(out, "div")
                .flag("data-cn-off", at != shown)
                .finish(&["cn-cal-month"], &Attrs::default());
            let Month {
                year,
                month: number,
            } = month[0].0;
            let _ = write!(
                out,
                "<div class=\"cn-cal-head\"><span class=\"cn-cal-title\">{} {year}</span>",
                MONTHS[usize::from(number - 1)]
            );
            for (by, label, arrow, end) in [
                (-1, "Previous month", icon::CHEVRON_LEFT, at == 0),
                (1, "Next month", icon::CHEVRON_RIGHT, at + 1 == months.len()),
            ] {
                Tag::open(out, "button")
                    .attr("type", "button")
                    .attr("data-cn-month", by)
                    .attr("aria-label", label)
                    .flag("disabled", end)
                    .finish(&["cn-cal-nav"], &Attrs::default());
                arrow.render_to(out);
                out.push_str("</button>");
            }
            out.push_str("</div>");
            self.month(out, month);
            out.push_str("</div>");
        }
        out.push_str("<span class=\"cn-sr\" role=\"status\"></span></div>");
        self.frame.messages(out);
        out.push_str("</fieldset>");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Month {
    year: u16,
    month: u8,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The month and day of a `YYYY-MM-DD` date.
fn parse(iso: &str) -> Option<(Month, u8)> {
    let mut parts = iso.split('-');
    let mut number = |width: usize| {
        let part = parts.next()?;
        (part.len() == width && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u16>().ok())?
    };
    let (year, month, day) = (number(4)?, number(2)?, number(2)?);
    let month = u8::try_from(month).ok().filter(|m| (1..=12).contains(m))?;
    let day = u8::try_from(day)
        .ok()
        .filter(|d| (1..=month_length(year, month)).contains(d))?;
    parts
        .next()
        .is_none()
        .then_some((Month { year, month }, day))
}

fn month_length(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The weekday of the first of the month, 0 for Monday (Sakamoto's method).
fn first_weekday(year: u16, month: u8) -> u8 {
    const OFFSETS: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    // January and February count as the end of the year before; 400 keeps year 0 positive.
    let year = u32::from(year) + 400 - u32::from(month < 3);
    let sunday_first =
        (year + year / 4 - year / 100 + year / 400 + OFFSETS[usize::from(month - 1)] + 1) % 7;
    // Below 7, so it fits.
    ((sunday_first + 6) % 7) as u8
}
