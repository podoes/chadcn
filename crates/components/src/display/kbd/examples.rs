//! The states of `kbd` in the gallery, by name.

use chadcn_components::kbd::Kbd;
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("default", keys)];

fn keys() -> Markup {
    row(&html! {
        span { "Open search with " (Kbd::new("Ctrl K")) }
        span { "Close with " (Kbd::new("Esc")) }
    })
}
