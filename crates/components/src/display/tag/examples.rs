//! The states of `tag` in the gallery, by name.

use chadcn_components::tag::Tag;
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("default", tags), ("long", long)];

fn tags() -> Markup {
    row(&html! {
        (Tag::new("rootless"))
        (Tag::new("arm64"))
        (Tag::new("Podman 5.6"))
    })
}

fn long() -> Markup {
    row(&html! {
        (Tag::new("a-label-so-long-that-it-cannot-possibly-fit-on-one-line-of-a-phone-screen"))
    })
}
