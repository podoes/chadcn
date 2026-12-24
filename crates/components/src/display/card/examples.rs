//! The states of `card` in the gallery, by name.

use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, Size, Variant};
use chadcn_components::card::Card;
use chadcn_components::icon;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", card), ("active", card_active)];

fn card() -> Markup {
    column(&html! {
        (Card::new().title("Domains").description("Where this app answers.")
            .action(Button::new("Add").size(Size::Small).icon(icon::PLUS).render())
            .body(html! { "api.example.com" })
            .footer(html! { (Button::new("Manage DNS").size(Size::Small).variant(Variant::Ghost)) }))
    })
}

fn card_active() -> Markup {
    column(&html! {
        (Card::new().title("Deploying").description("Commit a1b2c3, started 12 s ago.")
            .action(Badge::new("Building").tone(Tone::Warning).render())
            .active(true))
    })
}
