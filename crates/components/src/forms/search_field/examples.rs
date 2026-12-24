//! The states of `search_field` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::search_field::SearchField;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", search),
    ("filled", search_filled),
    ("disabled", search_disabled),
    ("focus", search_focus),
];

fn search() -> Markup {
    column(&html! {
        (SearchField::new(Label("Search"), "q")
            .placeholder("Search services, servers, logs").shortcut("Ctrl K"))
        (SearchField::new(Label("Filter apps"), "filter").placeholder("Filter apps"))
    })
}

fn search_filled() -> Markup {
    column(&html! {
        (SearchField::new(Label("Search logs"), "logs").value("connection refused by postgres")
            .shortcut("Ctrl K"))
    })
}

fn search_disabled() -> Markup {
    column(&html! {
        (SearchField::new(Label("Search servers"), "servers-off").placeholder("No servers yet")
            .disabled(true))
    })
}

fn search_focus() -> Markup {
    column(&html! {
        (SearchField::new(Label("Search"), "q-focus").value("api").flag("data-gallery-focus"))
    })
}
