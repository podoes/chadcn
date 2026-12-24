//! The states of `tabs` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::tabs::{LinkTabs, TabPanels};
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("links", link_tabs), ("panels", tab_panels)];

fn link_tabs() -> Markup {
    column(&html! {
        (LinkTabs::new(Label("App sections"))
            .current("Overview", "#").tab("Deployments", "#").tab("Logs", "#")
            .tab("Environment", "#").tab("Settings", "#"))
    })
}

fn tab_panels() -> Markup {
    column(&html! {
        (TabPanels::new(Id::new("settings"), Label("Settings"))
            .panel("General", html! { "The name and the server of this app." })
            .panel("Build", html! { "How an image is built from the repository." })
            .panel("Danger zone", html! { "Delete or transfer the app." }))
    })
}
