//! The states of `empty_state` in the gallery, by name.

use chadcn_components::button::{Button, Variant};
use chadcn_components::card::Card;
use chadcn_components::empty_state::EmptyState;
use chadcn_components::icon;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", empty_state)];

fn empty_state() -> Markup {
    column(&html! {
        (Card::new().body(EmptyState::new("No apps yet").icon(icon::INBOX)
            .description("Apps you deploy show up here with their status and address.")
            .action(Button::new("New app").variant(Variant::Primary).icon(icon::PLUS).render())
            .render()))
    })
}
