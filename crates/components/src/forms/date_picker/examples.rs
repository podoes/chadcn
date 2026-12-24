//! The states of `date_picker` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::date_picker::{DateInput, DayPicker};
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", dates),
    ("days", days),
    ("disabled", dates_disabled),
    ("error", dates_error),
    ("focus", day_focus),
];

fn dates() -> Markup {
    column(&html! {
        (DateInput::new(Label("Expires on"), "expires"))
        (DateInput::new(Label("Show logs from"), "from").value("2026-12-21")
            .min("2026-12-08").max("2026-12-22").help("Logs are kept for 14 days."))
    })
}

fn backups(name: &'static str) -> DayPicker<'static> {
    [
        "2026-11-28",
        "2026-11-30",
        "2026-12-08",
        "2026-12-09",
        "2026-12-10",
        "2026-12-11",
        "2026-12-14",
        "2026-12-15",
        "2026-12-21",
        "2026-12-22",
    ]
    .into_iter()
    .fold(
        DayPicker::new(Label("Day with a backup"), name),
        DayPicker::day,
    )
}

fn days() -> Markup {
    column(&html! { (backups("day").selected("2026-12-21")) })
}

fn dates_disabled() -> Markup {
    column(&html! {
        (DateInput::new(Label("Expires on"), "expires-off").value("2027-01-01").disabled(true))
        (backups("day-off").selected("2026-12-21").disabled(true))
        (DayPicker::new(Label("Day with logs"), "logs-none"))
    })
}

fn dates_error() -> Markup {
    column(&html! {
        (DateInput::new(Label("Expires on"), "expires-error").value("2026-12-01")
            .error("That day has passed."))
        (backups("day-error").required().error("Pick the day to restore."))
    })
}

fn day_focus() -> Markup {
    // One month only: the gallery focuses the first day, which has to be a shown one.
    column(&html! {
        (DayPicker::new(Label("Day with a backup"), "day-focus")
            .day("2026-12-21").day("2026-12-22").selected("2026-12-21")
            .flag("data-gallery-focus"))
    })
}
