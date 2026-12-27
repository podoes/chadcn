//! The states of `multi_select` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::multi_select::MultiSelect;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("open", open),
    ("empty", empty),
    ("error", error),
    ("disabled", disabled),
    ("long", long),
    ("focus", focus),
];

fn regions(name: &str) -> MultiSelect<'_> {
    MultiSelect::new(Label("Regions"), name)
        .group("Europe")
        .detailed("fsn", "Falkenstein", "Germany")
        .detailed("hki", "Helsinki", "Finland")
        .group("America")
        .detailed("ash", "Ashburn", "Virginia, United States")
        .selected("fsn")
        .selected("ash")
}

fn default() -> Markup {
    column(&html! { (regions("regions").help("The app runs in each of them.")) })
}

fn open() -> Markup {
    column(&html! { (regions("regions-open")) })
}

fn empty() -> Markup {
    column(&html! {
        (MultiSelect::new(Label("Notify"), "notify").placeholder("Add people")
            .option("ada", "Ada Lovelace").option("grace", "Grace Hopper"))
    })
}

fn error() -> Markup {
    column(&html! {
        (MultiSelect::new(Label("Events"), "events").placeholder("Choose events").required()
            .option("deploy", "Deploy failed").option("disk", "Disk nearly full")
            .error("Choose at least one event."))
    })
}

fn disabled() -> Markup {
    column(&html! { (regions("regions-off").disabled(true).help("Stop the app first.")) })
}

fn long() -> Markup {
    column(&html! {
        (MultiSelect::new(Label("Images"), "images")
            .option("1", "registry.internal.example.com/a-team-with-a-very-long-name/an-image:sha256-9f3c2ab0d1e4")
            .option("2", "averyveryveryveryveryveryveryveryveryverylongimagenamewithoutanyspaces")
            .option("3", "nginx")
            .selected("1").selected("2").selected("3"))
    })
}

fn focus() -> Markup {
    column(&html! { (regions("regions-focus").flag("data-gallery-focus")) })
}
