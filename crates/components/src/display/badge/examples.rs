//! The states of `badge` in the gallery, by name.

use chadcn_components::badge::{Badge, Tone};
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("default", badges)];

fn badges() -> Markup {
    row(&html! {
        (Badge::new("Running").tone(Tone::Success))
        (Badge::new("Deploying").tone(Tone::Warning))
        (Badge::new("Failed").tone(Tone::Danger))
        (Badge::new("Stopped"))
        (Badge::new("New").tone(Tone::Action))
        (Badge::new("v1.4.2").plain())
        (Badge::new("Building").tone(Tone::Warning).busy())
        (Badge::new("Pending").tone(Tone::Waiting))
        (Badge::new("Unreachable").tone(Tone::Unreachable))
        (Badge::new("Healthy").tone(Tone::Success).plain())
    })
}
