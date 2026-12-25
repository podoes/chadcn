//! The states of `key_value` in the gallery, by name.

use chadcn_components::key_value::KeyValue;
use chadcn_components::tag::Tag;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", facts), ("long", long)];

fn facts() -> Markup {
    column(
        &KeyValue::new()
            .row("Image", html! { "ghcr.io/chikof/api:9f3c2ab" })
            .row("Port", html! { "8080" })
            .row("Restart policy", Tag::new("on-failure").render())
            .render(),
    )
}

fn long() -> Markup {
    column(
        &KeyValue::new()
            .row(
                "Averyveryverylonglabelthatnobodywouldeverwritebutadatabasemight",
                html! { "short" },
            )
            .row(
                "Digest",
                html! { "sha256:9f3c2ab0d1e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0" },
            )
            .render(),
    )
}
