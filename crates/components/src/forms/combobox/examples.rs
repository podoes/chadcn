//! The states of `combobox` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::combobox::Combobox;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", combo),
    ("open", combo_open),
    ("error", combo_error),
];

fn combo() -> Markup {
    regions("combo-region")
}

fn combo_open() -> Markup {
    regions("combo-region-open")
}

fn regions(name: &str) -> Markup {
    column(&html! {
        (Combobox::new(Label("Region"), name).placeholder("Choose a region")
            .group("Europe")
            .detailed("fra", "Frankfurt", "Germany, 3 zones")
            .detailed("hki", "Helsinki", "Finland")
            .group("America")
            .detailed("ash", "Ashburn", "Virginia, United States")
            .help(html! { "Where the server runs. " a href="#regions" { "Compare regions" } "." }))
    })
}

fn combo_error() -> Markup {
    column(&html! {
        (Combobox::new(Label("Registry"), "combo-registry").required()
            .option("1", "ghcr.io/acme").option("2", "registry.example.com/a-very-long-name")
            .error("Pick where the image is pushed.").flag("data-gallery-focus"))
    })
}
