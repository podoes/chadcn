//! The states of `avatar` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::avatar::Avatar;
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("button", buttons), ("still", still), ("focus", focus)];

fn buttons() -> Markup {
    row(&html! {
        (Avatar::new(Label("Account"), "C"))
        (Avatar::new(Label("Team account"), "PK"))
    })
}

fn still() -> Markup {
    row(&html! {
        (Avatar::new(Label("Ada Lovelace"), "AL").still())
        (Avatar::new(Label("Too many letters"), "WWWWW").still())
    })
}

fn focus() -> Markup {
    row(&html! { (Avatar::new(Label("Account"), "C").flag("data-gallery-focus")) })
}
