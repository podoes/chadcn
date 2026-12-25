//! The states of `top_bar` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::button::IconButton;
use chadcn_components::command_menu::CommandMenu;
use chadcn_components::icon;
use chadcn_components::top_bar::TopBar;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", default)];

fn default() -> Markup {
    column(&html! {
        (TopBar::new()
            .start(CommandMenu::new(Id::new("bar-search"), Label("Search apps, logs, settings")).render())
            .end(IconButton::new(Label("Notifications"), icon::INFO).render()))
    })
}
