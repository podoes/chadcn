//! The states of `checkbox_group` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::checkbox_group::CheckboxGroup;
use chadcn_components::choice::Checkbox;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("flat", flat),
    ("error", error),
    ("disabled", disabled),
    ("long", long),
    ("focus", focus),
];

fn option(id: &'static str, text: &'static str) -> Checkbox<'static> {
    Checkbox::new(Label(text), id)
}

fn default() -> Markup {
    column(&html! {
        (CheckboxGroup::new(Label("Events"), "events-default")
            .section("Deploys")
            .option(option("ev-ok", "Deploy succeeded"))
            .option(option("ev-failed", "Deploy failed").checked(true))
            .option(option("ev-rollback", "Rollback started").checked(true))
            .section("Servers")
            .option(option("ev-down", "Server down").checked(true))
            .option(option("ev-back", "Server recovered").checked(true))
            .section("Backups and jobs")
            .option(option("ev-backup", "Backup failed"))
            .option(option("ev-cron", "Cron job failed"))
            .section("Quotas")
            .option(option("ev-quota", "Quota reached"))
            .help("Each event is sent once."))
    })
}

fn days(id: &'static str, days: [&'static str; 3]) -> CheckboxGroup<'static> {
    ["Monday", "Tuesday", "Wednesday"]
        .into_iter()
        .zip(days)
        .fold(CheckboxGroup::new(Label("Days"), id), |group, (day, id)| {
            group.option(Checkbox::new(Label(day), "days").id(id).value(day))
        })
}

fn flat() -> Markup {
    column(&html! { (days("days-flat", ["d-mon", "d-tue", "d-wed"])) })
}

fn error() -> Markup {
    column(
        &html! { (days("days-error", ["de-mon", "de-tue", "de-wed"]).error("Pick at least one day.")) },
    )
}

fn disabled() -> Markup {
    column(&html! { (days("days-off", ["do-mon", "do-tue", "do-wed"]).disabled(true)) })
}

fn long() -> Markup {
    column(&html! {
        (CheckboxGroup::new(Label("Send to"), "send-long")
            .section("averyveryveryveryveryverylongsectionname")
            .option(option("sl-1", "averyveryveryveryveryveryveryveryveryveryverylongchannelnamewithoutanyspaces").checked(true))
            .option(option("sl-2", "ops").help("A webhook on hooks.internal.example.com")))
    })
}

fn focus() -> Markup {
    column(&html! {
        (CheckboxGroup::new(Label("Reports"), "reports")
            .option(option("r-week", "Weekly").checked(true).flag("data-gallery-focus"))
            .option(option("r-month", "Monthly")))
    })
}
