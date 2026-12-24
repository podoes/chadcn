//! What the states in the components' `examples.rs` are made of. Ids are unique across
//! all states, so they can share one page.

use maud::{Markup, html};

/// What a component folder lists in its `examples.rs`: a state's name and view.
pub(crate) type Example = (&'static str, fn() -> Markup);

#[derive(Clone, Copy)]
pub(crate) struct State {
    pub(crate) component: &'static str,
    pub(crate) name: &'static str,
    pub(crate) view: fn() -> Markup,
}

pub(crate) fn row(content: &Markup) -> Markup {
    html! { div class="g-row" { (content) } }
}

pub(crate) fn column(content: &Markup) -> Markup {
    html! { div class="g-column" { (content) } }
}
