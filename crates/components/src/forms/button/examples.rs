//! The states of `button` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::button::{Button, IconButton, Size, Variant};
use chadcn_components::icon;
use maud::{Markup, html};

use crate::states::row;

pub(crate) const STATES: &[(&str, fn() -> Markup)] = &[
    ("default", buttons),
    ("sizes", button_sizes),
    ("icons", button_icons),
    ("disabled", buttons_disabled),
    ("loading", buttons_loading),
    ("focus", button_focus),
];

fn buttons() -> Markup {
    row(&html! {
        (Button::new("Deploy").variant(Variant::Primary))
        (Button::new("Redeploy"))
        (Button::new("Cancel").variant(Variant::Ghost))
        (Button::new("Stop app").variant(Variant::Danger))
        (Button::new("Delete app").variant(Variant::DangerSolid))
        (Button::link("Open site", "#"))
    })
}

fn button_sizes() -> Markup {
    row(&html! {
        (Button::new("Small").size(Size::Small))
        (Button::new("Medium"))
        (Button::new("Large").size(Size::Large))
    })
}

fn button_icons() -> Markup {
    row(&html! {
        (Button::new("New app").variant(Variant::Primary).icon(icon::PLUS))
        (Button::new("Copy URL").icon(icon::COPY))
        (IconButton::new(Label("Search"), icon::SEARCH))
        (IconButton::new(Label("Delete app"), icon::TRASH).variant(Variant::Danger))
        (IconButton::new(Label("More"), icon::ELLIPSIS).variant(Variant::Ghost))
    })
}

fn buttons_disabled() -> Markup {
    row(&html! {
        (Button::new("Deploy").variant(Variant::Primary).disabled(true))
        (Button::new("Redeploy").disabled(true))
        (Button::new("Delete app").variant(Variant::DangerSolid).disabled(true))
        (Button::link("Open site", "#").disabled(true))
        (IconButton::new(Label("Search disabled"), icon::SEARCH).disabled(true))
    })
}

fn buttons_loading() -> Markup {
    row(&html! {
        (Button::new("Deploying").variant(Variant::Primary).loading(true))
        (Button::new("Saving").loading(true))
    })
}

fn button_focus() -> Markup {
    row(&html! {
        (Button::new("Deploy").variant(Variant::Primary).flag("data-gallery-focus"))
        (Button::new("Redeploy"))
    })
}
