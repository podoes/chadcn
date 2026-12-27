//! The states of `data_table` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, Size, Variant};
use chadcn_components::choice::Segmented;
use chadcn_components::data_table::{DataColumn, DataTable, Order};
use chadcn_components::empty_state::EmptyState;
use chadcn_components::icon;
use chadcn_components::pagination::Pagination;
use chadcn_components::search_field::SearchField;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("selected", selected),
    ("stacked", stacked),
    ("plain", plain),
    ("empty", empty),
];

const APPS: [(&str, &str, &str, Tone, &str, &str); 5] = [
    (
        "1",
        "api",
        "Running",
        Tone::Success,
        "Falkenstein",
        "212 MB",
    ),
    (
        "2",
        "billing",
        "Running",
        Tone::Success,
        "Falkenstein",
        "188 MB",
    ),
    ("3", "search", "Failed", Tone::Danger, "Ashburn", "0 MB"),
    ("4", "web", "Running", Tone::Success, "Helsinki", "96 MB"),
    ("5", "worker", "Stopped", Tone::Neutral, "Ashburn", "0 MB"),
];

fn apps(id: &'static str) -> DataTable<'static> {
    let table = DataTable::new(Id::new(id), Label("Apps"))
        .sort_href("?sort={sort}")
        .sorted("name", Order::Ascending)
        .column(DataColumn::new("Name").sort("name"))
        .column(DataColumn::new("Status").sort("status"))
        .column("Region")
        .column(DataColumn::new("Memory").sort("memory").numeric())
        .bulk("#bulk", html! {
            (Button::new("Restart").submit().size(Size::Small).attr("name", "do").attr("value", "restart"))
            (Button::new("Delete").submit().size(Size::Small).variant(Variant::Danger)
                .attr("name", "do").attr("value", "delete"))
        });
    APPS.into_iter()
        .fold(table, |table, (key, name, status, tone, region, memory)| {
            table.row(
                key,
                Label(name),
                [
                    html! { (name) },
                    Badge::new(status).tone(tone).render(),
                    html! { (region) },
                    html! { (memory) },
                ],
            )
        })
}

fn default() -> Markup {
    column(&html! {
        (apps("apps")
            .toolbar(html! {
                form {
                    (SearchField::new(Label("Search apps"), "q").placeholder("Search apps"))
                    (Segmented::new(Label("Status"), "status").hide_label()
                        .option("all", "All").option("failed", "Failed").option("stopped", "Stopped"))
                }
                (Button::new("New app").variant(Variant::Primary).icon(icon::PLUS))
            })
            .footer(Pagination::new(Label("Apps"), 5, "?page={page}").note("1 to 5 of 23 apps").render()))
    })
}

fn selected() -> Markup {
    column(&html! { (apps("apps-selected").selected("2").selected("3")) })
}

fn stacked() -> Markup {
    column(&html! { (apps("apps-stacked").stacked().selected("2")) })
}

fn plain() -> Markup {
    column(&html! {
        (DataTable::new(Id::new("keys"), Label("API keys"))
            .column("Name").column("Last used")
            .row("1", Label("deploy"), [html! { "deploy" }, html! { "4 minutes ago" }])
            .row("2", Label("backup"), [html! { "backup" }, html! { "last night" }]))
    })
}

fn empty() -> Markup {
    column(&html! {
        (DataTable::new(Id::new("apps-none"), Label("Apps")).column("Name")
            .toolbar(html! { (SearchField::new(Label("Search apps by name"), "q-none").value("zzz")) })
            .empty(EmptyState::new("No app matches zzz")
                .description("Try another name, or clear the search.").render()))
    })
}
