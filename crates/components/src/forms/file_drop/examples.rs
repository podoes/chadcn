//! The states of `file_drop` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::file_drop::FileDrop;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", drops),
    ("disabled", drop_disabled),
    ("error", drop_error),
    ("focus", drop_focus),
];

fn drops() -> Markup {
    column(&html! {
        (FileDrop::new(Label("Drop compose.yml here"), "compose").accept(".yml,.yaml"))
        (FileDrop::new(Label("Drop certificates here"), "certs").multiple()
            .hint("or click to choose files").help("PEM format, at most 1 MB each."))
    })
}

fn drop_disabled() -> Markup {
    column(&html! {
        (FileDrop::new(Label("Drop a backup here"), "dump-off").disabled(true)
            .help("Stop the database first."))
    })
}

fn drop_error() -> Markup {
    column(&html! {
        (FileDrop::new(Label("Drop compose.yml here"), "compose-error").required()
            .error("That file has no services."))
    })
}

fn drop_focus() -> Markup {
    column(&html! {
        (FileDrop::new(Label("Drop compose.yml here"), "compose-focus").flag("data-gallery-focus"))
    })
}
