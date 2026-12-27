//! The states of `drawer` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, Variant};
use chadcn_components::choice::Switch;
use chadcn_components::drawer::Drawer;
use chadcn_components::field::{Input, SelectField, TextArea};
use chadcn_components::key_value::KeyValue;
use maud::{Markup, Render, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[
    ("closed", closed),
    ("open", edit),
    ("open-start", start),
    ("open-long", long),
];

fn closed() -> Markup {
    details(Id::new("deploy-details"))
}

fn start() -> Markup {
    details(Id::new("deploy-start"))
}

fn details(id: Id<'static>) -> Markup {
    row(&html! {
        (Button::new("Show deploy").opens(id))
        (Drawer::new(id, "Deploy a1b2c3").description("Started 4 minutes ago.").start()
            .body(KeyValue::new()
                .row("Status", Badge::new("Running").tone(Tone::Success).render())
                .row("Branch", html! { "main" })
                .row("Took", html! { "42 s" })
                .render()))
    })
}

fn edit() -> Markup {
    const ID: Id<'static> = Id::new("edit-app");
    row(&html! {
        (Button::new("Edit app").opens(ID))
        (Drawer::new(ID, "Edit api").description("Changes apply at the next deploy.")
            .body(html! {
                (Input::new(Label("Name"), "edit-name").value("api").flag("autofocus"))
                (SelectField::new(Label("Region"), "edit-region")
                    .option("fsn", "Falkenstein").option("ash", "Ashburn").selected("fsn"))
                (TextArea::new(Label("Deploy script"), "edit-script")
                    .value("cargo build --release\n./target/release/api"))
                (Switch::new(Label("Deploy on push"), "edit-push").checked(true))
            })
            .footer(html! {
                (Button::new("Cancel").closes(ID))
                (Button::new("Save changes").variant(Variant::Primary))
            }))
    })
}

fn long() -> Markup {
    const ID: Id<'static> = Id::new("long-drawer");
    row(&html! {
        (Button::new("Show all").opens(ID))
        (Drawer::new(ID, "averyveryveryveryveryveryveryveryverylongappname")
            .body((1..=40).fold(KeyValue::new(), |list, _| list
                .row("Digest", html! { "sha256:9f3c2ab0d1e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0" }))
                .render())
            .footer(html! { (Button::new("Close").closes(ID)) }))
    })
}
