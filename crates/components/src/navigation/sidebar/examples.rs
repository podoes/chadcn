//! The states of `sidebar` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{IconButton, Size, Variant};
use chadcn_components::icon;
use chadcn_components::menu::{Item, Menu};
use chadcn_components::sidebar::{NavFolder, NavGroup, NavItem, Sidebar};
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("folders-closed", folders_closed),
    ("long", long),
    ("busy-row", busy_row),
    ("focus", focus),
];

fn pages() -> NavGroup<'static> {
    NavGroup::new()
        .item(NavItem::new("Projects", "#projects").icon(icon::INBOX))
        .item(
            NavItem::new("Servers", "#servers")
                .icon(icon::UPLOAD)
                .badge(Badge::new("1 down").tone(Tone::Danger).render()),
        )
        .item(NavItem::new("Activity", "#activity").icon(icon::INFO))
}

fn project(prefix: &'static [&'static str; 3], open: bool) -> NavGroup<'static> {
    let [apps, data, old] = *prefix;
    NavGroup::new()
        .title("chiko-web")
        .actions(
            IconButton::new(Label("New folder"), icon::PLUS)
                .variant(Variant::Ghost)
                .size(Size::Small)
                .render(),
        )
        .folder(
            NavFolder::new(Id::new(apps), "Apps")
                .open(open)
                .item(NavItem::new("web", "#web"))
                .item(
                    NavItem::new("api", "#api")
                        .stays()
                        .badge(Badge::new("Deploying").tone(Tone::Warning).render()),
                )
                .item(NavItem::new("worker", "#worker")),
        )
        .folder(
            NavFolder::new(Id::new(data), "Data")
                .open(open)
                .item(NavItem::new("postgres", "#postgres").current())
                .item(NavItem::new("valkey", "#valkey"))
                .folder(
                    NavFolder::new(Id::new(old), "Old").item(NavItem::new("uploads", "#uploads")),
                ),
        )
        .item(
            NavItem::new("ollama", "#ollama").actions(
                Menu::new(
                    Id::new(match apps {
                        "apps-open" => "ollama-open",
                        "apps-shut" => "ollama-shut",
                        _ => "ollama-focus",
                    }),
                    Label("Actions for ollama"),
                )
                .icon_only(icon::ELLIPSIS)
                .align_end()
                .item(Item::link("Logs", "#logs"))
                .item(Item::button("Restart"))
                .render(),
            ),
        )
}

fn sidebar(prefix: &'static [&'static str; 3], open: bool) -> Markup {
    column(&html! {
        (Sidebar::new(Label("Main"))
            .header(html! { "podkit" })
            .group(pages())
            .group(project(prefix, open))
            .footer(html! { "chiko@example.com" }))
    })
}

fn default() -> Markup {
    sidebar(&["apps-open", "data-open", "old-open"], true)
}

fn folders_closed() -> Markup {
    sidebar(&["apps-shut", "data-shut", "old-shut"], false)
}

fn long() -> Markup {
    column(&html! {
        (Sidebar::new(Label("Long names"))
            .group(NavGroup::new()
                .title("averyveryveryveryveryveryveryveryveryverylongprojectname")
                .folder(NavFolder::new(Id::new("long-folder"), "A folder whose name goes on and on and on").open(true)
                    .item(NavItem::new("averyveryveryveryveryveryveryveryveryverylongappname", "#long")
                        .badge(Badge::new("Failed").tone(Tone::Danger).render())))))
        (Sidebar::new(Label("Empty")).group(NavGroup::new().title("No apps yet")))
    })
}

fn focus() -> Markup {
    column(&html! {
        (Sidebar::new(Label("Focused"))
            .group(NavGroup::new()
                .item(NavItem::new("Projects", "#projects").current())
                .item(NavItem::new("Servers", "#servers").flag("data-gallery-focus"))))
    })
}

// Links an app gives ids: listed once, open or closed, each row with its menu.
fn busy_row() -> Markup {
    let folder = |id: &'static str, menu: &'static str, name, open| {
        NavFolder::new(Id::new(id), name)
            .listed_once()
            .open(open)
            .item(
                NavItem::new("api", "#api")
                    .stays()
                    .badge(Badge::new("Deploying").tone(Tone::Warning).busy().render())
                    .actions(
                        Menu::new(Id::new(menu), Label("Actions for api"))
                            .icon_only(icon::ELLIPSIS)
                            .align_end()
                            .item(Item::button("Restart"))
                            .render(),
                    ),
            )
            .item(NavItem::new("web", "#web"))
    };
    column(&html! {
        (Sidebar::new(Label("Busy rows"))
            .group(NavGroup::new()
                .folder(folder("busy-open", "busy-open-menu", "Apps", true))
                .folder(folder("busy-shut", "busy-shut-menu", "Jobs", false))))
    })
}
