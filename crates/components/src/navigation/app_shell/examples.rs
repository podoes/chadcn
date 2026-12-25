//! The states of `app_shell` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::app_shell::AppShell;
use chadcn_components::command_menu::{CommandItem, CommandMenu, CommandResults};
use chadcn_components::icon;
use chadcn_components::page_head::PageHead;
use chadcn_components::sidebar::{NavFolder, NavGroup, NavItem, Sidebar};
use chadcn_components::top_bar::TopBar;
use maud::{Markup, Render, html};

use crate::states::Example;

pub(crate) const STATES: &[Example] = &[("default", default), ("open", open), ("rail", rail)];

fn shell(id: Id<'static>, folder: Id<'static>, bar: Markup) -> Markup {
    let nav = Sidebar::new(Label("Main"))
        .header(html! { "podkit" })
        .group(
            NavGroup::new()
                .item(NavItem::new("Projects", "#projects").current())
                .item(NavItem::new("Servers", "#servers")),
        )
        .group(
            NavGroup::new().title("chiko-web").folder(
                NavFolder::new(folder, "Apps")
                    .open(true)
                    .item(NavItem::new("web", "#web"))
                    .item(NavItem::new("api", "#api")),
            ),
        );
    html! {
        (AppShell::new(id, nav.render())
            .top(bar)
            .content(html! {
                (PageHead::new("Projects").description("Everything you run."))
                p { "The content of the page." }
            }))
    }
}

fn default() -> Markup {
    const SEARCH: Id<'static> = Id::new("shell-search");
    let window = CommandMenu::new(SEARCH, Label("Search everything")).results(
        CommandResults::new(SEARCH)
            .group("Resources")
            .item(CommandItem::link("api", "#api").detail("Application · chiko-web"))
            .item(CommandItem::link("web", "#web").detail("Application · chiko-web")),
    );
    let bar = TopBar::new()
        .start(window.render())
        .end(html! { "Account" });
    shell(Id::new("shell"), Id::new("shell-apps"), bar.render())
}

// Without the command window, which the gallery would open instead of the drawer.
fn open() -> Markup {
    let bar = TopBar::new().end(html! { "Account" });
    shell(
        Id::new("shell-open"),
        Id::new("shell-open-apps"),
        bar.render(),
    )
}

// Folded to icons; the names are still read out.
fn rail() -> Markup {
    let nav = Sidebar::new(Label("Rail"))
        .header(html! { "p" })
        .group(
            NavGroup::new()
                .item(
                    NavItem::new("Projects", "#projects")
                        .icon(icon::INBOX)
                        .current(),
                )
                .item(NavItem::new("Servers", "#servers").icon(icon::UPLOAD)),
        )
        .group(NavGroup::new().folder(
            NavFolder::new(Id::new("shell-rail-apps"), "Apps").item(NavItem::new("web", "#web")),
        ));
    let bar = TopBar::new().end(html! { "Account" });
    AppShell::new(Id::new("shell-rail"), nav.render())
        .top(bar.render())
        .content(html! { (PageHead::new("Projects")) })
        .class("cn-shell-rail")
        .render()
}
