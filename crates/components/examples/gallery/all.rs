// Written by build.rs from the folders of `src`. Do not edit.

use crate::states::Example;

#[path = "../../src/navigation/app_shell/examples.rs"]
mod app_shell;
#[path = "../../src/display/badge/examples.rs"]
mod badge;
#[path = "../../src/navigation/breadcrumb/examples.rs"]
mod breadcrumb;
#[path = "../../src/forms/button/examples.rs"]
mod button;
#[path = "../../src/display/card/examples.rs"]
mod card;
#[path = "../../src/forms/choice/examples.rs"]
mod choice;
#[path = "../../src/overlays/command_menu/examples.rs"]
mod command_menu;
#[path = "../../src/forms/date_picker/examples.rs"]
mod date_picker;
#[path = "../../src/overlays/dialog/examples.rs"]
mod dialog;
#[path = "../../src/display/empty_state/examples.rs"]
mod empty_state;
#[path = "../../src/forms/field/examples.rs"]
mod field;
#[path = "../../src/forms/file_drop/examples.rs"]
mod file_drop;
#[path = "../../src/display/icon/examples.rs"]
mod icon;
#[path = "../../src/overlays/menu/examples.rs"]
mod menu;
#[path = "../../src/navigation/page_head/examples.rs"]
mod page_head;
#[path = "../../src/navigation/pagination/examples.rs"]
mod pagination;
#[path = "../../src/forms/search_field/examples.rs"]
mod search_field;
#[path = "../../src/navigation/sidebar/examples.rs"]
mod sidebar;
#[path = "../../src/forms/slider/examples.rs"]
mod slider;
#[path = "../../src/forms/stepper/examples.rs"]
mod stepper;
#[path = "../../src/display/table/examples.rs"]
mod table;
#[path = "../../src/navigation/tabs/examples.rs"]
mod tabs;
#[path = "../../src/overlays/toast/examples.rs"]
mod toast;
#[path = "../../src/overlays/tooltip/examples.rs"]
mod tooltip;
#[path = "../../src/navigation/top_bar/examples.rs"]
mod top_bar;

/// The states each component folder brings.
#[rustfmt::skip]
pub(crate) const FOLDERS: &[(&str, &[Example])] = &[
    ("app_shell", app_shell::STATES),
    ("badge", badge::STATES),
    ("breadcrumb", breadcrumb::STATES),
    ("button", button::STATES),
    ("card", card::STATES),
    ("choice", choice::STATES),
    ("command_menu", command_menu::STATES),
    ("date_picker", date_picker::STATES),
    ("dialog", dialog::STATES),
    ("empty_state", empty_state::STATES),
    ("field", field::STATES),
    ("file_drop", file_drop::STATES),
    ("icon", icon::STATES),
    ("menu", menu::STATES),
    ("page_head", page_head::STATES),
    ("pagination", pagination::STATES),
    ("search_field", search_field::STATES),
    ("sidebar", sidebar::STATES),
    ("slider", slider::STATES),
    ("stepper", stepper::STATES),
    ("table", table::STATES),
    ("tabs", tabs::STATES),
    ("toast", toast::STATES),
    ("tooltip", tooltip::STATES),
    ("top_bar", top_bar::STATES),
];
