//! The states of `command_menu` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::command_menu::{CommandItem, CommandMenu, CommandResults};
use chadcn_components::icon;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("closed", closed),
    ("open", open),
    ("results", listed),
    ("empty", empty),
];

fn results(id: Id<'static>) -> CommandResults<'static> {
    CommandResults::new(id)
        .group("Resources")
        .item(
            CommandItem::link("api", "#api")
                .icon(icon::UPLOAD)
                .detail("Application · chiko-web · production"),
        )
        .item(
            CommandItem::link("api.chiko.dev", "#domain")
                .icon(icon::INFO)
                .detail("Domain · routes to api"),
        )
        .group("Pages and commands")
        .item(CommandItem::link("API tokens", "#tokens").detail("Settings"))
        .item(CommandItem::button("Restart api").detail("Opens the settings tab"))
}

fn closed() -> Markup {
    const ID: Id<'static> = Id::new("command-closed");
    column(&html! {
        (CommandMenu::new(ID, Label("Search apps, logs, settings")).results(results(ID)))
    })
}

fn open() -> Markup {
    const ID: Id<'static> = Id::new("command-open");
    column(&html! {
        (CommandMenu::new(ID, Label("Search everything")).value("api").results(results(ID)))
    })
}

// The lists on their own, as a server would patch them in.
fn listed() -> Markup {
    column(&html! {
        (results(Id::new("command-listed")))
    })
}

fn empty() -> Markup {
    column(&html! {
        (CommandResults::new(Id::new("command-empty")).empty("Nothing matches zzz"))
    })
}
