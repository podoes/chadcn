//! The states of `meter` in the gallery, by name.

use chadcn::Label;
use chadcn_components::meter::{Meter, ShareMeter, Tone};
use maud::{Markup, Render, html};

use crate::states::{Example, column, row};

pub(crate) const STATES: &[Example] = &[
    ("bar", bars),
    ("levels", levels),
    ("ring", rings),
    ("share", share),
    ("edges", edges),
];

fn bars() -> Markup {
    column(&html! {
        (Meter::new(Label("Processor"), 38.0))
        (Meter::new(Label("Uploading backup"), 64.0).tone(Tone::Action))
    })
}

fn levels() -> Markup {
    let memory = |value| {
        Meter::new(Label("Memory"), value)
            .limit(512.0, "MB")
            .warning_at(400.0)
            .danger_at(480.0)
    };
    column(&html! {
        (memory(210.0))
        (memory(430.0))
        (memory(490.0))
        (memory(610.0))
    })
}

fn rings() -> Markup {
    row(&html! {
        (Meter::new(Label("Processor"), 38.0).ring())
        (Meter::new(Label("Memory"), 71.0).ring().warning_at(70.0))
        (Meter::new(Label("Disk"), 94.0).ring().danger_at(90.0))
    })
}

fn share() -> Markup {
    let parts = [
        ("postgres", 380.0),
        ("web", 212.0),
        ("api", 96.0),
        ("worker", 71.0),
        ("valkey", 24.0),
    ];
    let memory = parts.into_iter().fold(
        ShareMeter::new(Label("Memory by service"))
            .total(1024.0)
            .unit("MB"),
        |meter, (name, amount)| meter.part(name, amount),
    );
    column(&html! {
        (memory)
        (memory.clone().part("caddy", 20.0).part("umami", 16.0))
    })
}

fn edges() -> Markup {
    column(&html! {
        (Meter::new(Label("Nothing"), 0.0))
        (Meter::new(Label("Below zero"), -40.0))
        (Meter::new(Label("Not a number"), f64::NAN))
        (Meter::new(Label("Averyverylongnameofadiskthatnobodycanbreakintotwolines"), 250.0).limit(100.0, "GB"))
        (ShareMeter::new(Label("Empty")).total(512.0).unit("MB").render())
    })
}
