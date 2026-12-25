//! The states of `confirm_dialog` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::button::{Button, Variant};
use chadcn_components::confirm_dialog::ConfirmDialog;
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("closed", confirm_plain), ("typed", confirm_typed)];

fn confirm_plain() -> Markup {
    const ID: Id<'static> = Id::new("revoke-key");
    row(&html! {
        (Button::new("Revoke key").variant(Variant::Danger).opens(ID))
        (ConfirmDialog::new(ID, "Revoke this key?",
            "Scripts that use it stop working at once.", Label("Revoke key"))
            .name("ci-deploy"))
    })
}

fn confirm_typed() -> Markup {
    const ID: Id<'static> = Id::new("delete-database");
    row(&html! {
        (Button::new("Delete database").variant(Variant::Danger).opens(ID))
        (ConfirmDialog::new(ID, "Delete this database?",
            "Its data and backups are removed. This cannot be undone.", Label("Delete database"))
            .name("orders-production").type_to_confirm())
    })
}
