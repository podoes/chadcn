//! The states of `table` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::card::Card;
use chadcn_components::empty_state::EmptyState;
use chadcn_components::icon;
use chadcn_components::menu::{Item, Menu};
use chadcn_components::table::{Column, Table};
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", table),
    ("empty", table_empty),
    ("rows", table_rows),
];

fn deployments() -> Table<'static> {
    Table::new(Label("Deployments"))
        .column("Commit")
        .column("Message")
        .column("Status")
        .column(Column::new("Duration").numeric())
}

fn table() -> Markup {
    let line = |commit: &str, message: &str, status: Badge<'_>, time: &str| {
        [
            html! { span class="cn-mono" { (commit) } },
            html! { span class="cn-strong" { (message) } },
            status.render(),
            html! { (time) },
        ]
    };
    column(&html! {
        (Card::new().flush().title("Deployments").body(deployments()
            .row(line("a1b2c3", "Add health check", Badge::new("Running").tone(Tone::Success), "42 s"))
            .row(line("9f8e7d", "Bump axum to 0.8", Badge::new("Failed").tone(Tone::Danger), "1 m 12 s"))
            .row(line("5c4b3a", "First release", Badge::new("Stopped"), "58 s"))
            .render()))
    })
}

fn table_empty() -> Markup {
    column(&html! {
        (Card::new().flush().body(deployments()
            .empty(EmptyState::new("No deployments yet")
                .description("Push to the connected branch and it shows up here.")
                .render())
            .render()))
    })
}

// A row named by its first cell, with its actions; on a phone each row is a block.
fn table_rows() -> Markup {
    let menu = Menu::new(Id::new("row-actions"), Label("Actions for web"))
        .icon_only(icon::ELLIPSIS)
        .align_end()
        .item(Item::button("Restart"));
    column(&html! {
        (Card::new().flush().body(Table::new(Label("Applications"))
            .column("Name")
            .column("Status")
            .column("")
            .row_headers()
            .stacked()
            .row([
                html! { "web" },
                Badge::new("Running").tone(Tone::Success).render(),
                menu.render(),
            ])
            .row([
                html! { "averyveryveryveryveryveryveryveryveryverylongappname" },
                Badge::new("Failed").tone(Tone::Danger).render(),
                html! {},
            ])
            .render()))
    })
}
