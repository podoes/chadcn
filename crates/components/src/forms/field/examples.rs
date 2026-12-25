//! The states of `field` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::field::{
    CopyField, Input, InputKind, PasswordField, SecretField, SelectField, TextArea,
};
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", fields),
    ("filled", fields_filled),
    ("error", fields_error),
    ("disabled", fields_disabled),
    ("focus", field_focus),
    ("values", field_values),
];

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
        (SelectField::new(Label("Runs on"), "runs-on")
            .group("Your servers").option("fsn", "fsn-1").disabled_option("nbg", "nbg-1 (offline)")
            .group("Lent to you").option("ada", "ada-1 (by Ada)"))
        (Input::new(Label("Restore to (UTC)"), "restore-to").kind(InputKind::DateTime)
            .value("2026-12-24T18:30"))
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

fn field_values() -> Markup {
    column(&html! {
        (CopyField::new(Label("Connection string"), "dsn",
            "postgres://api:x8Kq2@db.internal.example.com:5432/api_production?sslmode=require"))
        (SecretField::new(Label("API key"), "api-key", "/secrets/api-key")
            .help(html! { "Shown on request. " a href="#keys" { "Manage keys" } "." }))
    })
}
