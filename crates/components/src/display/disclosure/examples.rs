//! The states of `disclosure` in the gallery, by name.

use chadcn::Label;
use chadcn_components::disclosure::Disclosure;
use maud::{Markup, html};

use crate::states::Example;

pub(crate) const STATES: &[Example] = &[("stack", stack), ("long", long)];

fn stack() -> Markup {
    html! {
        div {
            (Disclosure::new(Label("Health check"), html! {
                "GET /healthz every 10 seconds. Three misses in a row and podkit restarts the app."
            }).open(true))
            (Disclosure::new(Label("Build arguments"), html! { "None yet." }))
            (Disclosure::new(Label("Labels"), html! { "None yet." }))
        }
    }
}

fn long() -> Markup {
    html! {
        div {
            (Disclosure::new(
                Label("Averylongsectionnamethathasnoplacetobreakandmustnotpushthechevronaway"),
                html! { "registry.internal.example.com/a-team-with-a-very-long-name/an-image-with-an-even-longer-name" },
            ).open(true))
        }
    }
}
