//! The states of `page_head` in the gallery, by name.

use chadcn::Label;
use chadcn_components::avatar::Avatar;
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, Variant};
use chadcn_components::icon;
use chadcn_components::page_head::PageHead;
use chadcn_components::tabs::LinkTabs;
use maud::{Markup, Render, html};

use crate::states::{Example, column, row};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("status", status),
    ("tabs", tabs),
    ("long", long),
];

fn default() -> Markup {
    column(&html! {
        (PageHead::new("chiko-web").description("Three apps and a database.").actions(row(&html! {
            (Button::new("Settings"))
            (Button::new("Create").variant(Variant::Primary).icon(icon::PLUS))
        })))
        (PageHead::new("Projects"))
    })
}

fn status() -> Markup {
    column(&html! {
        (PageHead::new("postgres-main")
            .mark(Avatar::new(Label("Postgres"), "Pg").render())
            .eyebrow(html! { "Database" })
            .beside(html! {
                (Badge::new("Running").tone(Tone::Success))
                (Badge::new("Local"))
            })
            .description("PostgreSQL 17 on edge-1.")
            .actions(Button::new("Restart").render()))
    })
}

fn tabs() -> Markup {
    column(&html! {
        (PageHead::new("api").description("Deployed 4 minutes ago.")
            .actions(Button::new("Deploy").variant(Variant::Primary).render())
            .tabs(LinkTabs::new(Label("Sections of api"))
                .current("Overview", "#").tab("Deployments", "#").tab("Logs", "#")
                .tab("Environment", "#").tab("Settings", "#").render()))
    })
}

fn long() -> Markup {
    column(&html! {
        (PageHead::new("averyveryveryveryveryveryveryveryveryveryveryverylongappname")
            .description("andadescriptionwithoutanyspacesthathastowrapsomewhereorthepagescrollssideways")
            .actions(Button::new("Deploy").render()))
    })
}
