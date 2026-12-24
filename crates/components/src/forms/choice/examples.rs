//! The states of `choice` in the gallery, by name.

use chadcn::Label;
use chadcn_components::choice::{Checkbox, RadioCards, Switch};
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", choices),
    ("disabled", choices_disabled),
    ("error", choices_error),
    ("radio-cards", radio_cards),
];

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
