//! The states of `chart` in the gallery, by name.

use chadcn::Label;
use chadcn_components::chart::{AreaChart, BarChart};
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("area", area),
    ("area-gaps", area_gaps),
    ("area-few", area_few),
    ("area-500", area_500),
    ("bars", bars),
    ("bars-gaps", bars_gaps),
    ("bars-few", bars_few),
    ("bars-500", bars_500),
];

const DAY: [f64; 25] = [
    22.0, 18.0, 14.0, 11.0, 9.0, 8.0, 10.0, 13.0, 21.0, 34.0, 46.0, 52.0, 61.0, 66.0, 58.0, 63.0,
    74.0, 82.0, 77.0, 88.0, 79.0, 71.0, 68.0, 74.0, 80.0,
];
const VOLUME: [f64; 24] = [
    12.0, 14.0, 11.0, 15.0, 13.0, 18.0, 16.0, 14.0, 42.0, 61.0, 38.0, 17.0, 15.0, 13.0, 14.0, 12.0,
    16.0, 15.0, 13.0, 14.0, 12.0, 11.0, 13.0, 15.0,
];

fn wave(at: u16) -> f64 {
    let at = f64::from(at);
    50.0 + 30.0 * (at / 23.0).sin() + 12.0 * (at / 3.0).sin()
}

fn area() -> Markup {
    column(
        &AreaChart::new(Label("Requests over the last day, with two deploys"), DAY)
            .mark(9)
            .mark(17)
            .x_label("yesterday 14:00")
            .x_label("02:00")
            .x_label("now")
            .render(),
    )
}

fn area_gaps() -> Markup {
    let values = DAY
        .iter()
        .enumerate()
        .map(|(at, &v)| (!matches!(at, 0 | 7..=9 | 11 | 20)).then_some(v));
    column(
        &AreaChart::new(Label("Requests with gaps"), values)
            .unit("req/s")
            .x_label("then")
            .x_label("now")
            .render(),
    )
}

fn area_few() -> Markup {
    column(&html! {
        (AreaChart::new(Label("No points"), [0.0; 0]))
        (AreaChart::new(Label("One point"), [5.0]))
        (AreaChart::new(Label("All gaps"), [None::<f64>, None]))
        (AreaChart::new(Label("Flat at zero"), [0.0, 0.0, 0.0]).height(60))
    })
}

fn area_500() -> Markup {
    column(&AreaChart::new(Label("Five hundred points"), (0..500).map(wave)).render())
}

fn bars() -> Markup {
    column(
        &BarChart::new(Label("Log volume per minute"), VOLUME)
            .hot(8)
            .hot(9)
            .hot(10)
            .x_label("24 minutes ago")
            .x_label("now")
            .render(),
    )
}

fn bars_gaps() -> Markup {
    let values = [Some(4.0), Some(0.0), None, Some(9.0), None, Some(2.0)];
    column(&BarChart::new(Label("Deploys per day"), values).render())
}

fn bars_few() -> Markup {
    column(&html! {
        (BarChart::new(Label("No bars"), [0.0; 0]))
        (BarChart::new(Label("One bar"), [5.0]))
    })
}

fn bars_500() -> Markup {
    column(
        &BarChart::new(Label("Five hundred bars"), (0..500).map(wave))
            .hot(250)
            .render(),
    )
}
