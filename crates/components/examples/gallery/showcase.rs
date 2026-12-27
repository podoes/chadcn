//! The components at work together, for the front page.

use chadcn::{Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, Variant};
use chadcn_components::card::Card;
use chadcn_components::chart::AreaChart;
use chadcn_components::choice::{Checkbox, RadioCards, Segmented, Switch};
use chadcn_components::field::{Input, SelectField};
use chadcn_components::icon;
use chadcn_components::menu::{Item, Menu};
use chadcn_components::meter::Meter;
use chadcn_components::notice::{self, Notice};
use chadcn_components::slider::Slider;
use chadcn_components::stat::{Stat, StatStrip};
use chadcn_components::stepper::Stepper;
use chadcn_components::steps::Steps;
use chadcn_components::table::{Column, Table};
use maud::{Markup, Render, html};

const REQUESTS: [f64; 25] = [
    22.0, 18.0, 14.0, 11.0, 9.0, 8.0, 10.0, 13.0, 21.0, 34.0, 46.0, 52.0, 61.0, 66.0, 58.0, 63.0,
    74.0, 82.0, 77.0, 88.0, 79.0, 71.0, 68.0, 74.0, 80.0,
];

pub(crate) fn showcase() -> Markup {
    html! {
        div class="g-show" {
            div class="g-show-side" { (new_app()) (deploying()) (scale()) }
            div class="g-show-main" {
                (StatStrip::new()
                    .stat(Stat::new(Label("Requests today"), "1.2 M").note("88 req/s at the peak"))
                    .stat(Stat::new(Label("Deploys this week"), "14").note("1 rolled back"))
                    .stat(Stat::new(Label("Uptime"), "99.98%").note("last 30 days")))
                (requests())
                (deployments())
                (resources())
            }
        }
    }
}

fn new_app() -> Markup {
    Card::new()
        .title("New app")
        .description("Deploy from a repository or an image.")
        .body(html! {
            form id="show-new" class="g-column" method="dialog" {
                (Input::new(Label("Name"), "show-name").value("storefront"))
                (RadioCards::new(Label("Source"), "show-source").stacked().selected("git")
                    .card("git", "Git repository", "Build on every push.")
                    .card("image", "Container image", "Run one from a registry."))
                (SelectField::new(Label("Region"), "show-region")
                    .option("fsn", "Falkenstein").option("helsinki", "Helsinki").selected("fsn"))
                (Switch::new(Label("Deploy on push"), "show-push").checked(true))
            }
        })
        .footer(html! {
            (Button::new("Cancel").variant(Variant::Ghost))
            (Button::new("Create app").variant(Variant::Primary))
        })
        .render()
}

fn deploying() -> Markup {
    Card::new()
        .active(true)
        .title("Deploying api")
        .description("Commit a1b2c3, started 12 s ago.")
        .action(Badge::new("Building").tone(Tone::Warning).busy().render())
        .body(
            Steps::new(Label("Deploy of api"))
                .step("Clone")
                .step("Build")
                .step("Start")
                .now(2)
                .render(),
        )
        .render()
}

fn requests() -> Markup {
    Card::new()
        .title("Requests")
        .description("Per second, over the last day.")
        .action(
            Segmented::new(Label("Period"), "show-period")
                .option("24h", "24 h")
                .option("7d", "7 d")
                .option("30d", "30 d")
                .selected("24h")
                .hide_label()
                .small()
                .render(),
        )
        .body(
            AreaChart::new(Label("Requests per second over the last day"), REQUESTS)
                .unit("req/s")
                .x_label("yesterday")
                .x_label("now")
                .render(),
        )
        .render()
}

fn deployments() -> Markup {
    let row = |app: &str, status: Badge<'_>, took: &str, menu: &'static str| {
        let actions = Menu::new(Id::new(menu), Label("Actions"))
            .icon_only(icon::ELLIPSIS)
            .ghost()
            .align_end()
            .item(Item::button("Copy URL").icon(icon::COPY))
            .item(Item::button("Redeploy").icon(icon::UPLOAD))
            .separator()
            .item(Item::button("Delete").icon(icon::TRASH).danger());
        [
            html! { (app) },
            status.render(),
            html! { (took) },
            actions.render(),
        ]
    };
    let table = Table::new(Label("Latest deployments"))
        .row_headers()
        .column("App")
        .column("Status")
        .column(Column::new("Took").numeric())
        .column("")
        .row(row(
            "web",
            Badge::new("Running").tone(Tone::Success),
            "42 s",
            "show-web",
        ))
        .row(row(
            "worker",
            Badge::new("Failed").tone(Tone::Danger),
            "1 m 12 s",
            "show-worker",
        ))
        .row(row("cron", Badge::new("Stopped"), "58 s", "show-cron"));
    Card::new().flush().body(table.render()).render()
}

fn scale() -> Markup {
    Card::new()
        .title("Scale")
        .body(html! {
            div class="g-column" {
                (Slider::new(Label("Memory limit"), "show-memory").min(64).max(2048).step(64)
                    .value(768).unit("MB"))
                (Stepper::new(Label("Copies"), "show-copies").min(1).max(8).value(2))
                (Checkbox::new(Label("Restart when it crashes"), "show-restart").checked(true))
            }
        })
        .render()
}

fn resources() -> Markup {
    Card::new()
        .title("Server")
        .body(html! {
            div class="g-column" {
                (Meter::new(Label("Processor"), 38.0))
                (Meter::new(Label("Memory"), 430.0).limit(512.0, "MB").warning_at(400.0))
                (Notice::new("The certificate expires in 3 days.").tone(notice::Tone::Warning))
            }
        })
        .render()
}
