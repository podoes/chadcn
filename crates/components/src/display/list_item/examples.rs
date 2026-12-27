//! The states of `list_item` in the gallery, by name.

use chadcn::Label;
use chadcn_components::badge::{self, Badge};
use chadcn_components::button::{Button, IconButton, Size, Variant};
use chadcn_components::card::Card;
use chadcn_components::icon;
use chadcn_components::list_item::{List, ListItem, Tone};
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("actions", actions),
    ("plain", plain),
    ("long", long),
    ("code", code),
];

fn default() -> Markup {
    column(&html! {
        (Card::new().title("Image scans").flush().body(List::new(Label("Image scans"))
            .item(ListItem::new("storefront").href("#storefront").icon(icon::TRIANGLE_ALERT).tone(Tone::Warning)
                .detail("Application in Shop")
                .status(Badge::new("2 critical").tone(badge::Tone::Danger).render()))
            .item(ListItem::new("orders").href("#orders").icon(icon::CHECK).tone(Tone::Success)
                .detail("Database in Shop")
                .status(Badge::new("Clean").tone(badge::Tone::Success).render()))
            .item(ListItem::new("assistant").href("#assistant").icon(icon::MINUS)
                .detail("Model in Shop").status(Badge::new("Not scanned yet").render()))
            .render()))
    })
}

fn row_actions(turn: &'static str, delete: &'static str) -> Markup {
    html! {
        (Button::new(turn).size(Size::Small))
        (IconButton::new(Label(delete), icon::TRASH).size(Size::Small).variant(Variant::Ghost))
    }
}

fn actions() -> Markup {
    column(&html! {
        (Card::new().title("Rules").flush().body(List::new(Label("Rules"))
            .item(ListItem::new("Failures to chat")
                .detail("Deploy failed, Server down. Sent to ops.")
                .status(Badge::new("On").tone(badge::Tone::Success).render())
                .actions(row_actions("Turn off", "Delete Failures to chat")))
            .item(ListItem::new("Backups by email")
                .detail("Backup failed, Restore drill failed. Sent to Ada.")
                .status(Badge::new("Off").render())
                .actions(row_actions("Turn on", "Delete Backups by email")))
            .render()))
    })
}

fn plain() -> Markup {
    column(&html! {
        (Card::new().title("Incidents").flush().body(List::new(Label("Incidents"))
            .item(ListItem::new("Down 2 hours ago").detail("Back up after 4 min"))
            .item(ListItem::new("Down 3 days ago").detail("Back up after 31 s"))
            .render()))
    })
}

fn code() -> Markup {
    column(&html! {
        (Card::new().title("Variables").flush().body(List::new(Label("Variables"))
            .item(ListItem::new("DATABASE_URL").mono().detail("Value hidden")
                .status(Badge::new("Secret").render()))
            .item(ListItem::new("LOG_LEVEL").mono().detail("info"))
            .render()))
    })
}

fn long() -> Markup {
    column(&html! {
        (Card::new().title("Registries").flush().body(List::new(Label("Registries"))
            .item(ListItem::new("registry.internal.example.com/a-team-with-a-very-long-name/an-image")
                .icon(icon::CHECK)
                .detail("averyveryveryveryveryveryveryveryveryveryverylongaccountnamewithoutanyspaces")
                .status(Badge::new("Signed in").tone(badge::Tone::Success).render())
                .actions(row_actions("Turn off", "Delete the registry")))
            .render()))
    })
}
