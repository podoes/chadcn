//! The states of `uptime_bar` in the gallery, by name.

use chadcn::Label;
use chadcn_components::uptime_bar::{Day, UptimeBar};
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", days), ("edges", edges)];

fn history(count: usize) -> impl Iterator<Item = Day> {
    (0..count).map(move |n| match n {
        13 => Day::Degraded,
        28 => Day::Down,
        n if n + 1 == count => Day::NoData,
        _ => Day::Up,
    })
}

fn days() -> Markup {
    column(
        &UptimeBar::new(Label("api.chiko.dev, last 60 days"))
            .days(history(60))
            .range("60 days ago", "today")
            .render(),
    )
}

fn edges() -> Markup {
    column(&html! {
        (UptimeBar::new(Label("No history")))
        (UptimeBar::new(Label("One day")).day(Day::Down))
        (UptimeBar::new(Label("Five hundred days")).days(history(500)))
    })
}
