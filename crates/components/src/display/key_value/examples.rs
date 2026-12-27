//! The states of `key_value` in the gallery, by name.

use chadcn_components::key_value::{KeyValue, Layout};
use chadcn_components::tag::Tag;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", facts),
    ("beside", beside),
    ("above", above),
    ("long", long),
    ("long-beside", long_beside),
];

fn facts() -> Markup {
    column(
        &KeyValue::new()
            .row("Image", html! { "ghcr.io/chikof/api:9f3c2ab" })
            .row("Port", html! { "8080" })
            .row("Restart policy", Tag::new("on-failure").render())
            .render(),
    )
}

fn beside() -> Markup {
    column(
        &KeyValue::new()
            .layout(Layout::Beside)
            .row("Address", html! { "edge-1.example.com:22" })
            .row(
                "Podman socket",
                html! { code { "/run/user/1000/podman/podman.sock" } },
            )
            .row("Agent version", html! { "0.3.1" })
            .render(),
    )
}

fn above() -> Markup {
    column(
        &KeyValue::new()
            .layout(Layout::Above)
            .row("Container port", html! { "8080" })
            .row("Memory limit", html! { "512 MB" })
            .row("CPU limit", html! { "No limit" })
            .render(),
    )
}

fn long_beside() -> Markup {
    column(
        &KeyValue::new()
            .layout(Layout::Beside)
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
