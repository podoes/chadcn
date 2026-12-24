//! The states of `stepper` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::stepper::Stepper;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", steppers),
    ("disabled", stepper_disabled),
    ("error", stepper_error),
    ("focus", stepper_focus),
];

fn steppers() -> Markup {
    column(&html! {
        (Stepper::new(Label("Copies"), "copies").min(1).max(8).value(2))
        (Stepper::new(Label("Days to keep backups"), "keep").min(7).step(7).max(365)
            .help("Older ones are deleted at night."))
    })
}

fn stepper_disabled() -> Markup {
    column(&html! {
        (Stepper::new(Label("Copies"), "copies-off").value(1).disabled(true)
            .help("A database runs one copy."))
    })
}

fn stepper_error() -> Markup {
    column(&html! {
        (Stepper::new(Label("Copies"), "copies-error").max(8).value(8)
            .error("The server has room for 3."))
    })
}

fn stepper_focus() -> Markup {
    column(&html! {
        (Stepper::new(Label("Copies"), "copies-focus").min(1).value(1).flag("data-gallery-focus"))
    })
}
