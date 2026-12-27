// Written by build.rs from the folders of `src`. Do not edit.

use crate::states::Example;

#[path = "../../src/navigation/app_shell/examples.rs"]
mod app_shell;
#[path = "../../src/display/avatar/examples.rs"]
mod avatar;
#[path = "../../src/display/badge/examples.rs"]
mod badge;
#[path = "../../src/navigation/breadcrumb/examples.rs"]
mod breadcrumb;
#[path = "../../src/forms/button/examples.rs"]
mod button;
#[path = "../../src/display/card/examples.rs"]
mod card;
#[path = "../../src/display/chart/examples.rs"]
mod chart;
#[path = "../../src/forms/checkbox_group/examples.rs"]
mod checkbox_group;
#[path = "../../src/forms/choice/examples.rs"]
mod choice;
#[path = "../../src/display/code_block/examples.rs"]
mod code_block;
#[path = "../../src/forms/combobox/examples.rs"]
mod combobox;
#[path = "../../src/overlays/command_menu/examples.rs"]
mod command_menu;
#[path = "../../src/overlays/confirm_dialog/examples.rs"]
mod confirm_dialog;
#[path = "../../src/display/data_table/examples.rs"]
mod data_table;
#[path = "../../src/forms/date_picker/examples.rs"]
mod date_picker;
#[path = "../../src/forms/date_range/examples.rs"]
mod date_range;
#[path = "../../src/overlays/dialog/examples.rs"]
mod dialog;
#[path = "../../src/display/disclosure/examples.rs"]
mod disclosure;
#[path = "../../src/overlays/drawer/examples.rs"]
mod drawer;
#[path = "../../src/display/empty_state/examples.rs"]
mod empty_state;
#[path = "../../src/forms/field/examples.rs"]
mod field;
#[path = "../../src/forms/file_drop/examples.rs"]
mod file_drop;
#[path = "../../src/display/icon/examples.rs"]
mod icon;
#[path = "../../src/display/kbd/examples.rs"]
mod kbd;
#[path = "../../src/display/key_value/examples.rs"]
mod key_value;
#[path = "../../src/display/list_item/examples.rs"]
mod list_item;
#[path = "../../src/display/log_view/examples.rs"]
mod log_view;
#[path = "../../src/overlays/menu/examples.rs"]
mod menu;
#[path = "../../src/display/meter/examples.rs"]
mod meter;
#[path = "../../src/forms/multi_select/examples.rs"]
mod multi_select;
#[path = "../../src/display/notice/examples.rs"]
mod notice;
#[path = "../../src/forms/one_time_code/examples.rs"]
mod one_time_code;
#[path = "../../src/navigation/page_head/examples.rs"]
mod page_head;
#[path = "../../src/navigation/pagination/examples.rs"]
mod pagination;
#[path = "../../src/forms/permission_grid/examples.rs"]
mod permission_grid;
#[path = "../../src/overlays/popover/examples.rs"]
mod popover;
#[path = "../../src/forms/save_bar/examples.rs"]
mod save_bar;
#[path = "../../src/forms/schedule_field/examples.rs"]
mod schedule_field;
#[path = "../../src/forms/search_field/examples.rs"]
mod search_field;
#[path = "../../src/navigation/sidebar/examples.rs"]
mod sidebar;
#[path = "../../src/forms/slider/examples.rs"]
mod slider;
#[path = "../../src/display/stat/examples.rs"]
mod stat;
#[path = "../../src/forms/stepper/examples.rs"]
mod stepper;
#[path = "../../src/display/steps/examples.rs"]
mod steps;
#[path = "../../src/display/table/examples.rs"]
mod table;
#[path = "../../src/navigation/tabs/examples.rs"]
mod tabs;
#[path = "../../src/display/tag/examples.rs"]
mod tag;
#[path = "../../src/overlays/toast/examples.rs"]
mod toast;
#[path = "../../src/overlays/tooltip/examples.rs"]
mod tooltip;
#[path = "../../src/navigation/top_bar/examples.rs"]
mod top_bar;
#[path = "../../src/display/uptime_bar/examples.rs"]
mod uptime_bar;

/// The states each component folder brings.
#[rustfmt::skip]
pub(crate) const FOLDERS: &[(&str, &[Example])] = &[
    ("app_shell", app_shell::STATES),
    ("avatar", avatar::STATES),
    ("badge", badge::STATES),
    ("breadcrumb", breadcrumb::STATES),
    ("button", button::STATES),
    ("card", card::STATES),
    ("chart", chart::STATES),
    ("checkbox_group", checkbox_group::STATES),
    ("choice", choice::STATES),
    ("code_block", code_block::STATES),
    ("combobox", combobox::STATES),
    ("command_menu", command_menu::STATES),
    ("confirm_dialog", confirm_dialog::STATES),
    ("data_table", data_table::STATES),
    ("date_picker", date_picker::STATES),
    ("date_range", date_range::STATES),
    ("dialog", dialog::STATES),
    ("disclosure", disclosure::STATES),
    ("drawer", drawer::STATES),
    ("empty_state", empty_state::STATES),
    ("field", field::STATES),
    ("file_drop", file_drop::STATES),
    ("icon", icon::STATES),
    ("kbd", kbd::STATES),
    ("key_value", key_value::STATES),
    ("list_item", list_item::STATES),
    ("log_view", log_view::STATES),
    ("menu", menu::STATES),
    ("meter", meter::STATES),
    ("multi_select", multi_select::STATES),
    ("notice", notice::STATES),
    ("one_time_code", one_time_code::STATES),
    ("page_head", page_head::STATES),
    ("pagination", pagination::STATES),
    ("permission_grid", permission_grid::STATES),
    ("popover", popover::STATES),
    ("save_bar", save_bar::STATES),
    ("schedule_field", schedule_field::STATES),
    ("search_field", search_field::STATES),
    ("sidebar", sidebar::STATES),
    ("slider", slider::STATES),
    ("stat", stat::STATES),
    ("stepper", stepper::STATES),
    ("steps", steps::STATES),
    ("table", table::STATES),
    ("tabs", tabs::STATES),
    ("tag", tag::STATES),
    ("toast", toast::STATES),
    ("tooltip", tooltip::STATES),
    ("top_bar", top_bar::STATES),
    ("uptime_bar", uptime_bar::STATES),
];
