//! The states of `stat` in the gallery, by name.

use chadcn::Label;
use chadcn_components::stat::{Stat, StatStrip};
use maud::{Markup, Render};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("one", one), ("strip", strip), ("long", long)];

fn one() -> Markup {
    column(
        &Stat::new(Label("Deploys today"), "14")
            .note("2 rolled back")
            .render(),
    )
}

fn strip() -> Markup {
    StatStrip::new()
        .stat(Stat::new(Label("Services"), "6").note("5 up, 1 failing"))
        .stat(Stat::new(Label("Deploys today"), "14").note("2 rolled back"))
        .stat(Stat::new(Label("Memory"), "3.1 GB").note("of 8 GB"))
        .render()
}

fn long() -> Markup {
    StatStrip::new()
        .stat(
            Stat::new(
                Label("Requestsservedsincethelastrestartofeverything"),
                "18446744073709551615",
            )
            .note("registry.internal.example.com/a-very-long-image-name"),
        )
        .stat(Stat::new(Label("Errors"), "0"))
        .render()
}
