//! The states of `one_time_code` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::one_time_code::OneTimeCode;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("filled", filled),
    ("error", error),
    ("disabled", disabled),
    ("focus", focus),
];

fn default() -> Markup {
    column(&html! {
        (OneTimeCode::new(Label("Code from your authenticator app"), "code").required()
            .help(html! { "No phone at hand? " a href="#recovery" { "Use a recovery code" } "." }))
    })
}

fn filled() -> Markup {
    column(&html! {
        (OneTimeCode::new(Label("Six digits"), "code-6").value("204816"))
        (OneTimeCode::new(Label("Four digits"), "code-4").digits(4).value("37"))
        (OneTimeCode::new(Label("Eight digits"), "code-8").digits(8).value("90210467"))
    })
}

fn error() -> Markup {
    column(&html! {
        (OneTimeCode::new(Label("Code from your email"), "code-error").value("111111")
            .error("That code has expired. Ask for a new one."))
    })
}

fn disabled() -> Markup {
    column(&html! {
        (OneTimeCode::new(Label("Code from your email"), "code-off").disabled(true)
            .help("Send the code first."))
    })
}

fn focus() -> Markup {
    column(&html! {
        (OneTimeCode::new(Label("Code from your authenticator app"), "code-focus").value("204")
            .flag("data-gallery-focus"))
    })
}
