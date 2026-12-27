//! When something runs again and again: picked in words, sent as a cron expression.
//!
//! ## Use when
//! - A backup, a report or a job repeats: every 5 minutes, daily at 03:00, on Mondays.
//!
//! ## Use instead
//! - One date: use [`DateInput`](super::date_picker::DateInput).
//! - A period of days: use [`DateRange`](super::date_range::DateRange).
//! - Only a few fixed schedules: use [`SelectField`](super::field::SelectField).
//!
//! ## Accessibility
//! - The label is the `<legend>`; how often, the days and the time are native controls with
//!   names of their own.
//! - The cron expression is a text input. It shows for a schedule the controls cannot say, on
//!   "Custom", and always without script.
//!
//! ## Value
//! Five cron fields, or nothing for "Off", which is offered unless the field is `required`.
//! The server checks it: a custom one can be anything.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::schedule_field::ScheduleField;
//! use maud::Render;
//!
//! let backups = ScheduleField::new(Label("Schedule"), "backup_schedule")
//!     .value("0 3 * * *")
//!     .zone("UTC")
//!     .flag("data-bind:backup_schedule");
//! assert!(backups.render().into_string().contains("value=\"0 3 * * *\""));
//! ```
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::schedule_field::ScheduleField;
//! use maud::{Render, html};
//!
//! // The server answers with the next runs, patched into the preview by its id.
//! let job = ScheduleField::new(Label("Runs"), "schedule")
//!     .required()
//!     .preview(html! { p id="next-runs" role="status" { "Next run: 28 December, 03:00" } })
//!     .attr("data-on:input__debounce.400ms", "@post('/jobs/preview')");
//! assert!(job.render().into_string().contains("id=\"next-runs\""));
//! ```

use std::fmt::Display;

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render};

use super::field::Frame;
use super::icon;

/// How often, as the script and the parts name it.
const REPEATS: [(&str, &str); 7] = [
    ("off", "Off"),
    ("minutes", "By the minute"),
    ("hours", "By the hour"),
    ("daily", "Daily"),
    ("weekly", "Weekly"),
    ("monthly", "Monthly"),
    ("custom", "Custom (cron)"),
];

/// Those that divide an hour, so the steps stay even across it.
const MINUTES: [(&str, &str); 7] = [
    ("1", "minute"),
    ("2", "2 minutes"),
    ("5", "5 minutes"),
    ("10", "10 minutes"),
    ("15", "15 minutes"),
    ("20", "20 minutes"),
    ("30", "30 minutes"),
];

/// Those that divide a day.
const HOURS: [(&str, &str); 7] = [
    ("1", "hour"),
    ("2", "2 hours"),
    ("3", "3 hours"),
    ("4", "4 hours"),
    ("6", "6 hours"),
    ("8", "8 hours"),
    ("12", "12 hours"),
];

/// Cron's number of each day, in the order of a week.
const DAYS: [(u8, &str); 7] = [
    (1, "Monday"),
    (2, "Tuesday"),
    (3, "Wednesday"),
    (4, "Thursday"),
    (5, "Friday"),
    (6, "Saturday"),
    (0, "Sunday"),
];

/// A labelled schedule. Attributes go on the `<input>` that holds the cron expression, which
/// fires `input` and `change` however it was set.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct ScheduleField<'a> {
    frame: Frame<'a>,
    value: Option<&'a str>,
    zone: Option<&'a str>,
    preview: Markup,
    attrs: Attrs,
}

impl<'a> ScheduleField<'a> {
    /// A schedule that is off, submitted as `name`, which is its id too.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            value: None,
            zone: None,
            preview: Markup::default(),
            attrs: Attrs::default(),
        }
    }

    /// An id for the input, when the name is taken on the page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.frame.id = Some(id);
        self
    }

    /// The cron expression it starts with: five fields.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// The time zone the times are in, said after them.
    pub fn zone(mut self, zone: &'a str) -> Self {
        self.zone = Some(zone);
        self
    }

    /// Under the controls, such as the next runs. Give it an id of its own to patch.
    pub fn preview(mut self, preview: Markup) -> Self {
        self.preview = preview;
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

    /// It cannot be off.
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

impl Attributes for ScheduleField<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

fn select(
    out: &mut String,
    part: &str,
    label: &str,
    options: impl IntoIterator<Item = (impl Display, impl Display)>,
) {
    out.push_str("<span class=\"cn-select\">");
    Tag::open(out, "select")
        .attr("data-cn-sched", part)
        .attr("aria-label", label)
        .finish(&["cn-input"], &Attrs::default());
    for (value, text) in options {
        Tag::open(out, "option")
            .attr("value", value)
            .finish(&[], &Attrs::default());
        text.to_string().render_to(out);
        out.push_str("</option>");
    }
    out.push_str("</select>");
    icon::CHEVRON_DOWN.render_to(out);
    out.push_str("</span>");
}

/// Opens a part that shows for the named choices only.
fn part(out: &mut String, shows_for: &str) {
    Tag::open(out, "span")
        .attr("data-cn-for", shows_for)
        .flag("hidden", true)
        .finish(&["cn-sched-part"], &Attrs::default());
}

impl Render for ScheduleField<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let id = frame.id();
        Tag::open(out, "fieldset")
            .attr("data-ui", "schedule-field")
            .maybe("aria-describedby", frame.described_by())
            .flag("disabled", frame.disabled)
            .finish(
                &[
                    "cn-field",
                    "cn-fieldset",
                    if frame.error.is_some() {
                        "cn-sched-invalid"
                    } else {
                        ""
                    },
                ],
                &Attrs::default(),
            );
        out.push_str("<legend class=\"cn-label\">");
        frame.label.0.render_to(out);
        out.push_str("</legend><div class=\"cn-sched\">");
        let off = usize::from(frame.required);
        select(out, "repeat", "Repeats", REPEATS.into_iter().skip(off));

        part(out, "minutes");
        out.push_str("every ");
        select(out, "minutes", "Minutes between runs", MINUTES);
        out.push_str("</span>");
        part(out, "hours");
        out.push_str("every ");
        select(out, "hours", "Hours between runs", HOURS);
        out.push_str(
            " at minute <input type=\"number\" min=\"0\" max=\"59\" step=\"1\" value=\"0\" \
             required data-cn-sched=\"minute\" aria-label=\"Minute of the hour\" \
             class=\"cn-input cn-sched-minute\"></span>",
        );
        part(out, "weekly");
        out.push_str("on <span role=\"group\" aria-label=\"Days\" class=\"cn-sched-days\">");
        for (day, name) in DAYS {
            out.push_str("<label class=\"cn-sched-day\">");
            Tag::open(out, "input")
                .attr("type", "checkbox")
                .attr("value", day)
                .attr("data-cn-sched", "day")
                .attr("aria-label", name)
                .finish(&[], &Attrs::default());
            name[..2].render_to(out);
            out.push_str("</label>");
        }
        out.push_str("</span></span>");
        part(out, "monthly");
        out.push_str("on day ");
        select(
            out,
            "date",
            "Day of the month",
            // Later days are missing from some months, and cron would skip those.
            (1..=28).map(|day| (day, day)),
        );
        out.push_str("</span>");
        part(out, "daily weekly monthly");
        out.push_str(
            "at <input type=\"time\" value=\"03:00\" required data-cn-sched=\"time\" \
             aria-label=\"Time\" class=\"cn-input cn-sched-time\">",
        );
        if let Some(zone) = self.zone {
            out.push(' ');
            zone.render_to(out);
        }
        out.push_str("</span>");

        Tag::open(out, "input")
            .attr("id", id)
            .attr("name", frame.name)
            .attr("type", "text")
            .maybe("value", self.value)
            .attr("placeholder", "0 3 * * *")
            .attr("aria-label", "Cron expression")
            .attr("autocomplete", "off")
            .attr("autocapitalize", "none")
            .attr("spellcheck", "false")
            .maybe("aria-describedby", frame.described_by())
            .maybe("aria-invalid", frame.invalid())
            .flag("required", frame.required)
            .finish(&["cn-input", "cn-sched-cron"], &self.attrs);
        out.push_str("</div>");
        self.preview.render_to(out);
        frame.messages(out);
        out.push_str("</fieldset>");
    }
}
