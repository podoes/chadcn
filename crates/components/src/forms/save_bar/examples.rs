//! The states of `save_bar` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::field::Input;
use chadcn_components::save_bar::SaveBar;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("dirty", save_dirty), ("error", save_error)];

fn save_dirty() -> Markup {
    column(&html! {
        form id="save-name-form" class="g-column" {
            (Input::new(Label("Name"), "save-name").value("api"))
            (SaveBar::new(&["name"]).flag("data-dirty"))
        }
    })
}

fn save_error() -> Markup {
    column(&html! {
        form id="save-host-form" class="g-column" {
            (Input::new(Label("SMTP host"), "save-host").value("mail.example.com"))
            (SaveBar::new(&["host"]).flag("data-dirty")
                .error("The server could not connect to mail.example.com."))
        }
    })
}
