//! The states of `steps` in the gallery, by name.

use chadcn::Label;
use chadcn_components::steps::Steps;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("running", running),
    ("failed", failed),
    ("done", done),
    ("compact", compact),
    ("long", long),
];

fn deploy(label: &'static str) -> Steps<'static> {
    ["Clone", "Build", "Start", "Health check", "Switch traffic"]
        .into_iter()
        .fold(Steps::new(Label(label)), Steps::step)
}

fn running() -> Markup {
    column(&html! { (deploy("Deploying api").now(4)) })
}

fn failed() -> Markup {
    column(&html! { (deploy("Deploying umami").now(2).failed(true)) })
}

fn done() -> Markup {
    column(&html! { (deploy("Deploying web").now(6)) })
}

fn compact() -> Markup {
    column(&html! {
        (deploy("Deploying worker").now(3).compact())
        (deploy("Deploying ollama").now(2).failed(true).compact())
    })
}

fn long() -> Markup {
    column(&html! {
        (Steps::new(Label("Restoring"))
            .step("Downloadingthebackupfromtheremotestoragebucket")
            .step("Verify")
            .now(1))
        (Steps::new(Label("Nothing to do")))
    })
}
