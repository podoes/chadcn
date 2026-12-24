//! Every component in every state. A state is one function; the gallery, its
//! `/index.json` and the tests read this table. Ids are unique across the whole table, so
//! all states can share one page.

use chadcn::{Attributes, Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, IconButton, Size, Variant};
use chadcn_components::card::Card;
use chadcn_components::choice::{Checkbox, RadioCards, Switch};
use chadcn_components::dialog::Dialog;
use chadcn_components::empty_state::EmptyState;
use chadcn_components::field::{Input, InputKind, PasswordField, SelectField, TextArea};
use chadcn_components::icon::{self, Icon};
use chadcn_components::menu::{Item, Menu};
use chadcn_components::table::{Column, Table};
use chadcn_components::tabs::{LinkTabs, TabPanels};
use chadcn_components::toast::{Toast, Tone as ToastTone};
use chadcn_components::tooltip::Tooltip;
use maud::{Markup, Render, html};

pub(crate) struct State {
    pub(crate) component: &'static str,
    pub(crate) name: &'static str,
    pub(crate) view: fn() -> Markup,
}

const fn state(component: &'static str, name: &'static str, view: fn() -> Markup) -> State {
    State {
        component,
        name,
        view,
    }
}

pub(crate) const STATES: &[State] = &[
    state("button", "default", buttons),
    state("button", "sizes", button_sizes),
    state("button", "icons", button_icons),
    state("button", "disabled", buttons_disabled),
    state("button", "loading", buttons_loading),
    state("button", "focus", button_focus),
    state("field", "default", fields),
    state("field", "filled", fields_filled),
    state("field", "error", fields_error),
    state("field", "disabled", fields_disabled),
    state("field", "focus", field_focus),
    state("choice", "default", choices),
    state("choice", "disabled", choices_disabled),
    state("choice", "error", choices_error),
    state("choice", "radio-cards", radio_cards),
    state("dialog", "closed", dialog_confirm),
    state("dialog", "open", dialog_form),
    state("menu", "closed", menu_text),
    state("menu", "open", menu_icon),
    state("tabs", "links", link_tabs),
    state("tabs", "panels", tab_panels),
    state("card", "default", card),
    state("card", "active", card_active),
    state("badge", "default", badges),
    state("table", "default", table),
    state("table", "empty", table_empty),
    state("toast", "tones", toasts),
    state("empty_state", "default", empty_state),
    state("tooltip", "closed", tooltip),
    state("tooltip", "open", tooltip_open),
    state("icon", "default", icons),
];

fn row(content: &Markup) -> Markup {
    html! { div class="g-row" { (content) } }
}

fn column(content: &Markup) -> Markup {
    html! { div class="g-column" { (content) } }
}

fn buttons() -> Markup {
    row(&html! {
        (Button::new("Deploy").variant(Variant::Primary))
        (Button::new("Redeploy"))
        (Button::new("Cancel").variant(Variant::Ghost))
        (Button::new("Stop app").variant(Variant::Danger))
        (Button::new("Delete app").variant(Variant::DangerSolid))
        (Button::link("Open site", "#"))
    })
}

fn button_sizes() -> Markup {
    row(&html! {
        (Button::new("Small").size(Size::Small))
        (Button::new("Medium"))
        (Button::new("Large").size(Size::Large))
    })
}

fn button_icons() -> Markup {
    row(&html! {
        (Button::new("New app").variant(Variant::Primary).icon(icon::PLUS))
        (Button::new("Copy URL").icon(icon::COPY))
        (IconButton::new(Label("Search"), icon::SEARCH))
        (IconButton::new(Label("Delete app"), icon::TRASH).variant(Variant::Danger))
        (IconButton::new(Label("More"), icon::ELLIPSIS).variant(Variant::Ghost))
    })
}

fn buttons_disabled() -> Markup {
    row(&html! {
        (Button::new("Deploy").variant(Variant::Primary).disabled(true))
        (Button::new("Redeploy").disabled(true))
        (Button::new("Delete app").variant(Variant::DangerSolid).disabled(true))
        (Button::link("Open site", "#").disabled(true))
        (IconButton::new(Label("Search disabled"), icon::SEARCH).disabled(true))
    })
}

fn buttons_loading() -> Markup {
    row(&html! {
        (Button::new("Deploying").variant(Variant::Primary).loading(true))
        (Button::new("Saving").loading(true))
    })
}

fn button_focus() -> Markup {
    row(&html! {
        (Button::new("Deploy").variant(Variant::Primary).flag("data-gallery-focus"))
        (Button::new("Redeploy"))
    })
}

fn fields() -> Markup {
    column(&html! {
        (Input::new(Label("App name"), "app-name").placeholder("my-app")
            .help("Lowercase letters, digits and dashes."))
        (PasswordField::new(Label("Password"), "password"))
        (TextArea::new(Label("Environment"), "environment").rows(3))
        (SelectField::new(Label("Server"), "server")
            .option("fsn", "fsn-1 (Falkenstein)")
            .option("nbg", "nbg-1 (Nuremberg)"))
    })
}

fn fields_filled() -> Markup {
    column(&html! {
        (Input::new(Label("Domain"), "domain").kind(InputKind::Url)
            .value("https://api.example.com"))
        (TextArea::new(Label("Deploy script"), "script")
            .value("cargo build --release\n./target/release/api").help("Runs before the health check."))
    })
}

fn fields_error() -> Markup {
    column(&html! {
        (Input::new(Label("Email"), "email-error").kind(InputKind::Email).value("ada@")
            .error("Enter a full email address.").required())
        (PasswordField::new(Label("New password"), "password-error").new_password()
            .help("At least 12 characters.").error("That is 7 characters."))
        (SelectField::new(Label("Registry"), "registry-error").option("", "Choose a registry")
            .error("Pick where the image is pushed."))
    })
}

fn fields_disabled() -> Markup {
    column(&html! {
        (Input::new(Label("Server ID"), "server-id").value("srv_01HZX3").disabled(true))
        (SelectField::new(Label("Region"), "region-off").option("eu", "Europe").disabled(true))
    })
}

fn field_focus() -> Markup {
    column(&html! {
        (Input::new(Label("Project name"), "project").value("podkit").flag("data-gallery-focus"))
    })
}

fn choices() -> Markup {
    column(&html! {
        (Checkbox::new(Label("Back up this volume"), "backup").checked(true)
            .help("Every night, kept for 14 days."))
        (Checkbox::new(Label("Send a test notification"), "test-note"))
        (Switch::new(Label("Force HTTPS"), "https").checked(true)
            .help("Redirects plain HTTP requests."))
        (Switch::new(Label("Deploy on push"), "autodeploy"))
    })
}

fn choices_disabled() -> Markup {
    column(&html! {
        (Checkbox::new(Label("Back up this volume"), "backup-off").checked(true).disabled(true))
        (Switch::new(Label("Deploy on push"), "autodeploy-off").disabled(true)
            .help("Connect a Git provider first."))
    })
}

fn choices_error() -> Markup {
    column(&html! {
        (Checkbox::new(Label("I have a recent backup"), "has-backup")
            .error("Confirm before restoring.").required())
    })
}

fn radio_cards() -> Markup {
    column(&html! {
        (RadioCards::new(Label("Source"), "source")
            .card("git", "Git repository", "Build on every push.")
            .card("image", "Container image", "Run an image from a registry.")
            .card("compose", "Compose file", "Several containers at once.")
            .selected("git"))
    })
}

fn dialog_confirm() -> Markup {
    const ID: Id<'static> = Id::new("delete-app");
    row(&html! {
        (Button::new("Delete app").variant(Variant::Danger).opens(ID))
        (Dialog::new(ID, "Delete api?")
            .description("The app, its domains and its volumes are removed. This cannot be undone.")
            .footer(html! {
                (Button::new("Cancel").closes(ID).flag("autofocus"))
                (Button::new("Delete app").variant(Variant::DangerSolid))
            }))
    })
}

fn dialog_form() -> Markup {
    const ID: Id<'static> = Id::new("add-domain");
    row(&html! {
        (Button::new("Add domain").variant(Variant::Primary).icon(icon::PLUS).opens(ID))
        (Dialog::new(ID, "Add a domain")
            .description("Point its DNS at this server first.")
            .body(html! {
                form id="add-domain-form" method="dialog" class="g-column" {
                    (Input::new(Label("Domain"), "new-domain").placeholder("app.example.com")
                        .flag("autofocus"))
                    (Switch::new(Label("Get a certificate"), "certificate").checked(true))
                }
            })
            .footer(html! {
                (Button::new("Cancel").closes(ID))
                (Button::new("Add domain").variant(Variant::Primary).submit()
                    .attr("form", "add-domain-form"))
            }))
    })
}

fn actions(menu: Menu<'static>) -> Menu<'static> {
    menu.item(Item::link("Open logs", "#").icon(icon::SEARCH))
        .item(Item::button("Redeploy").icon(icon::PLUS))
        .item(Item::button("Copy URL").icon(icon::COPY))
        .item(Item::button("Roll back").disabled(true))
        .separator()
        .item(Item::button("Delete app").icon(icon::TRASH).danger())
}

fn menu_text() -> Markup {
    row(&actions(Menu::new(Id::new("app-menu"), Label("Actions"))).render())
}

fn menu_icon() -> Markup {
    row(&actions(
        Menu::new(Id::new("row-menu"), Label("Actions for api")).icon_only(icon::ELLIPSIS),
    )
    .render())
}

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

fn card() -> Markup {
    column(&html! {
        (Card::new().title("Domains").description("Where this app answers.")
            .action(Button::new("Add").size(Size::Small).icon(icon::PLUS).render())
            .body(html! { "api.example.com" })
            .footer(html! { (Button::new("Manage DNS").size(Size::Small).variant(Variant::Ghost)) }))
    })
}

fn card_active() -> Markup {
    column(&html! {
        (Card::new().title("Deploying").description("Commit a1b2c3, started 12 s ago.")
            .action(Badge::new("Building").tone(Tone::Warning).render())
            .active(true))
    })
}

fn badges() -> Markup {
    row(&html! {
        (Badge::new("Running").tone(Tone::Success))
        (Badge::new("Deploying").tone(Tone::Warning))
        (Badge::new("Failed").tone(Tone::Danger))
        (Badge::new("Stopped"))
        (Badge::new("New").tone(Tone::Action))
        (Badge::new("v1.4.2").plain())
    })
}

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

fn toasts() -> Markup {
    column(&html! {
        (Toast::new("Settings saved").persist())
        (Toast::new("Deployed api").description("Live at api.example.com.")
            .tone(ToastTone::Success).persist())
        (Toast::new("Certificate expires soon").description("Renewal runs tonight.")
            .tone(ToastTone::Warning).persist())
        (Toast::new("Deploy failed").description("The health check did not answer within 30 s.")
            .tone(ToastTone::Danger))
    })
}

fn empty_state() -> Markup {
    column(&html! {
        (Card::new().body(EmptyState::new("No apps yet").icon(icon::INBOX)
            .description("Apps you deploy show up here with their status and address.")
            .action(Button::new("New app").variant(Variant::Primary).icon(icon::PLUS).render())
            .render()))
    })
}

fn tip(id: &'static str, label: &'static str) -> Markup {
    row(&Tooltip::new(
        Id::new(id),
        label,
        IconButton::new(Label(label), icon::COPY)
            .flag("data-gallery-focus")
            .render(),
    )
    .render())
}

fn tooltip() -> Markup {
    tip("tip-copy", "Copy connection string")
}

fn tooltip_open() -> Markup {
    tip("tip-copy-open", "Copy webhook URL")
}

fn icons() -> Markup {
    const ALL: [(&str, Icon); 15] = [
        ("CHECK", icon::CHECK),
        ("CHEVRON_DOWN", icon::CHEVRON_DOWN),
        ("CIRCLE_ALERT", icon::CIRCLE_ALERT),
        ("CIRCLE_CHECK", icon::CIRCLE_CHECK),
        ("COPY", icon::COPY),
        ("ELLIPSIS", icon::ELLIPSIS),
        ("EYE", icon::EYE),
        ("EYE_OFF", icon::EYE_OFF),
        ("INBOX", icon::INBOX),
        ("INFO", icon::INFO),
        ("PLUS", icon::PLUS),
        ("SEARCH", icon::SEARCH),
        ("TRASH", icon::TRASH),
        ("TRIANGLE_ALERT", icon::TRIANGLE_ALERT),
        ("X", icon::X),
    ];
    html! {
        div class="g-icons" {
            @for (name, icon) in ALL { span { (icon) code { (name) } } }
        }
    }
}
