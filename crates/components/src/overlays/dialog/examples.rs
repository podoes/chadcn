//! The states of `dialog` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::button::{Button, Variant};
use chadcn_components::choice::Switch;
use chadcn_components::dialog::Dialog;
use chadcn_components::field::Input;
use chadcn_components::icon;
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[
    ("closed", dialog_confirm),
    ("open", dialog_form),
    ("wide", dialog_wide),
];

fn dialog_wide() -> Markup {
    const ID: Id<'static> = Id::new("compare-plans");
    row(&html! {
        (Button::new("Compare").opens(ID))
        (Dialog::new(ID, "Compare recipes")
            .wide()
            .body(html! { p { "Room for two columns; on a phone this is a sheet from the bottom." } })
            .footer(html! { (Button::new("Done").closes(ID)) }))
    })
}

fn dialog_confirm() -> Markup {
    const ID: Id<'static> = Id::new("delete-app");
    row(&html! {
        (Button::new("Delete app").variant(Variant::Danger).opens(ID))
        (Dialog::new(ID, "Delete api?")
            .description("The app, its domains and its volumes are removed. This cannot be undone.")
            .footer(html! {
                (Button::new("Cancel").closes(ID).flag("autofocus"))
                (Button::new("Delete app").variant(Variant::DangerSolid))
            }))
    })
}

fn dialog_form() -> Markup {
    const ID: Id<'static> = Id::new("add-domain");
    row(&html! {
        (Button::new("Add domain").variant(Variant::Primary).icon(icon::PLUS).opens(ID))
        (Dialog::new(ID, "Add a domain")
            .description("Point its DNS at this server first.")
            .body(html! {
                form id="add-domain-form" method="dialog" class="g-column" {
                    (Input::new(Label("Domain"), "new-domain").placeholder("app.example.com")
                        .flag("autofocus"))
                    (Switch::new(Label("Get a certificate"), "certificate").checked(true))
                }
            })
            .footer(html! {
                (Button::new("Cancel").closes(ID))
                (Button::new("Add domain").variant(Variant::Primary).submit()
                    .attr("form", "add-domain-form"))
            }))
    })
}
