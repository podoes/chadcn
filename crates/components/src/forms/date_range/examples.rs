//! The states of `date_range` in the gallery, by name.

use chadcn::Label;
use chadcn_components::date_range::DateRange;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("open", open),
    ("empty", empty),
    ("error", error),
    ("disabled", disabled),
];

// A server works these out from today, in its own time zone.
fn period(from: &'static str, to: &'static str) -> DateRange<'static> {
    DateRange::new(Label("Period"), from, to)
        .value("2026-03-09", "2026-03-22")
        .max("2026-04-22")
        .preset("Last 7 days", "2026-03-16", "2026-03-22")
        .preset("Last 14 days", "2026-03-09", "2026-03-22")
        .preset("This month", "2026-03-01", "2026-03-31")
        .preset("Last month", "2026-02-01", "2026-02-28")
}

fn default() -> Markup {
    column(&html! { (period("from", "to").help("Days are counted in UTC.")) })
}

fn open() -> Markup {
    column(&html! { (period("from-open", "to-open")) })
}

fn empty() -> Markup {
    column(&html! {
        (DateRange::new(Label("Maintenance"), "start", "end").placeholder("Not planned"))
    })
}

fn error() -> Markup {
    column(&html! {
        (period("from-error", "to-error").error("Logs are kept for 7 days."))
    })
}

fn disabled() -> Markup {
    column(&html! { (period("from-off", "to-off").disabled(true)) })
}
