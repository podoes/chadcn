//! The states of `pagination` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::pagination::Pagination;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", default), ("ends", ends), ("large", large)];

fn default() -> Markup {
    column(&html! {
        (Pagination::new(Label("Backups"), 11, "?page={page}").current(3)
            .note("41 to 60 of 214 backups"))
    })
}

fn ends() -> Markup {
    column(&html! {
        (Pagination::new(Label("First of many"), 9, "?page={page}"))
        (Pagination::new(Label("Last of many"), 9, "?page={page}").current(9))
        (Pagination::new(Label("Only page"), 0, "?page={page}").note("Nothing yet"))
    })
}

fn large() -> Markup {
    column(&html! {
        (Pagination::new(Label("Log lines"), u32::MAX, "?page={page}").current(2_000_000_000)
            .class("large-numbers"))
    })
}
