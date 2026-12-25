//! The states of `choice` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::choice::{Checkbox, RadioCard, RadioCards, Segmented, Switch};
use chadcn_components::icon;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", choices),
    ("disabled", choices_disabled),
    ("error", choices_error),
    ("radio-cards", radio_cards),
    ("radio-cards-rich", radio_cards_rich),
    ("segmented", segmented),
    ("segmented-disabled", segmented_disabled),
    ("focus", segmented_focus),
];

fn segmented() -> Markup {
    column(&html! {
        (Segmented::new(Label("View"), "view").icon_option("list", icon::INBOX, "List")
            .icon_option("canvas", icon::COPY, "Canvas").hide_label())
        (Segmented::new(Label("Period"), "range").option("1h", "1 h").option("24h", "24 h")
            .option("7d", "7 d").option("30d", "30 d").selected("24h"))
        (Segmented::new(Label("Log level"), "level").option("all", "All").option("warn", "Warnings")
            .option("error", "Errors").small().help("Applies to the live log."))
    })
}

fn segmented_disabled() -> Markup {
    column(&html! {
        (Segmented::new(Label("Restart"), "restart-off").option("crash", "On crash")
            .option("always", "Always").disabled(true))
        (Segmented::new(Label("Protocol"), "protocol").option("tcp", "TCP").option("udp", "UDP")
            .error("This port is HTTP only."))
    })
}

fn segmented_focus() -> Markup {
    column(&html! {
        (Segmented::new(Label("Period"), "range-focus").option("1h", "1 h").option("24h", "24 h")
            .flag("data-gallery-focus"))
    })
}

fn choices() -> Markup {
    column(&html! {
        (Checkbox::new(Label("Back up this volume"), "backup").checked(true)
            .help("Every night, kept for 14 days."))
        (Checkbox::new(Label("Send a test notification"), "test-note"))
        (Switch::new(Label("Force HTTPS"), "https").checked(true)
            .help("Redirects plain HTTP requests."))
        (Switch::new(Label("Deploy on push"), "autodeploy"))
    })
}

fn choices_disabled() -> Markup {
    column(&html! {
        (Checkbox::new(Label("Back up this volume"), "backup-off").checked(true).disabled(true))
        (Switch::new(Label("Deploy on push"), "autodeploy-off").disabled(true)
            .help("Connect a Git provider first."))
    })
}

fn choices_error() -> Markup {
    column(&html! {
        (Checkbox::new(Label("I have a recent backup"), "has-backup")
            .error("Confirm before restoring.").required())
    })
}

fn radio_cards() -> Markup {
    column(&html! {
        (RadioCards::new(Label("Source"), "source")
            .card("git", "Git repository", "Build on every push.")
            .card("image", "Container image", "Run an image from a registry.")
            .card("compose", "Compose file", "Several containers at once.")
            .selected("git"))
    })
}

fn radio_cards_rich() -> Markup {
    column(&html! {
        (RadioCards::new(Label("Recipe"), "recipe")
            .item(RadioCard::new("q4", "Q4 · llama.cpp", "Download 4.4 GB · needs about 6 GB")
                .tag(Badge::new("Fits").tone(Tone::Success).render())
                .details(html! { span { "Runs on the GPU." } span { "Verified on this server." } }))
            .item(RadioCard::new("f16", "F16 · vLLM", "Needs more memory than this server has.")
                .disabled(true))
            .selected("q4")
            .stacked())
    })
}
