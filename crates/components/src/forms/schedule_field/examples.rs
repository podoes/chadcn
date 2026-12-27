//! The states of `schedule_field` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::schedule_field::ScheduleField;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("weekly", weekly),
    ("monthly", monthly),
    ("hours", hours),
    ("minutes", minutes),
    ("custom", custom),
    ("off", off),
    ("error", error),
    ("disabled", disabled),
    ("focus", focus),
];

fn default() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched")
            .value("0 3 * * *")
            .zone("UTC")
            .preview(html! { p class="cn-help" { "Next runs: 28 December 03:00, 29 December 03:00" } }))
    })
}

fn weekly() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched-week").value("30 4 * * 1-5").zone("UTC"))
    })
}

fn monthly() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Send the invoice"), "sched-month").value("0 9 1 * *").required())
    })
}

fn hours() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Check for updates"), "sched-hours").value("15 */6 * * *"))
    })
}

fn minutes() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Clean up"), "sched-minutes").value("*/5 * * * *"))
    })
}

fn custom() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched-custom")
            .value("0 9-17/2 * 1,6 MON-FRI")
            .help("Five fields: minute, hour, day, month and weekday."))
    })
}

fn off() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched-off")
            .help("Without a schedule, backups run only when you start them."))
    })
}

fn error() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched-error")
            .value("0 25 * * *")
            .error("The hour must be 0 to 23."))
    })
}

fn disabled() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched-disabled").value("0 3 * * 0").disabled(true))
    })
}

fn focus() -> Markup {
    column(&html! {
        (ScheduleField::new(Label("Schedule"), "sched-focus")
            .value("0 9-17 * * *")
            .flag("data-gallery-focus"))
    })
}
