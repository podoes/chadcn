//! The states of `breadcrumb` in the gallery, by name.

use chadcn::Label;
use chadcn_components::breadcrumb::Breadcrumb;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", default), ("long", long)];

fn default() -> Markup {
    column(&html! {
        (Breadcrumb::new(Label("Breadcrumb"), "api")
            .parent("Projects", "#projects").parent("chiko-web", "#chiko-web"))
        (Breadcrumb::new(Label("Only page"), "Projects"))
    })
}

fn long() -> Markup {
    column(&html! {
        (Breadcrumb::new(Label("Deep trail"), "averyveryveryveryveryveryveryveryveryverylongdomainname.example.com")
            .parent("Projects", "#projects")
            .parent("chiko-web", "#chiko-web")
            .parent("Production environment", "#production")
            .parent("api", "#api")
            .parent("Domains", "#domains"))
    })
}
