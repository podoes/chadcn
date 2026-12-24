//! The states of `menu` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::icon;
use chadcn_components::menu::{Item, Menu};
use maud::{Markup, Render};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("closed", menu_text), ("open", menu_icon)];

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
