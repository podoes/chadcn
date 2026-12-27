//! The states of `popover` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::button::{Button, Variant};
use chadcn_components::choice::Checkbox;
use chadcn_components::field::SelectField;
use chadcn_components::icon;
use chadcn_components::popover::Popover;
use maud::{Markup, html};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[
    ("closed", closed),
    ("open", open),
    ("open-text", text),
    ("disabled", disabled),
];

fn closed() -> Markup {
    row(&html! {
        (Popover::new(Id::new("columns"), Label("Columns")).body(html! {
            (Checkbox::new(Label("Region"), "column-region").checked(true))
            (Checkbox::new(Label("Memory"), "column-memory").checked(true))
            (Checkbox::new(Label("Last deploy"), "column-deploy"))
        }))
    })
}

fn open() -> Markup {
    row(&html! {
        (Popover::new(Id::new("filters"), Label("Filters")).body(html! {
            (SelectField::new(Label("Region"), "filter-region")
                .option("", "Any").option("fsn", "Falkenstein").option("ash", "Ashburn"))
            (Checkbox::new(Label("Only failing"), "filter-failing").checked(true)
                .help("Apps whose last deploy failed."))
            (Button::new("Show results").variant(Variant::Primary)
                .attr("popovertarget", "filters").attr("popovertargetaction", "hide"))
        }))
    })
}

fn text() -> Markup {
    row(&html! {
        "Memory limit, 512 MB"
        (Popover::new(Id::new("about-limit"), Label("About this limit")).icon_only(icon::INFO)
            .body(html! { p { "Your plan sets it. An app that needs more is restarted." } }))
    })
}

fn disabled() -> Markup {
    row(&html! {
        (Popover::new(Id::new("filters-off"), Label("Filters")).disabled(true))
    })
}
