// Written by build.rs from the folders of `src`. Do not edit.

use chadcn::Part;

use crate::Source;

#[path = "navigation/app_shell/app_shell.rs"]
pub mod app_shell;
#[path = "display/avatar/avatar.rs"]
pub mod avatar;
#[path = "display/badge/badge.rs"]
pub mod badge;
#[path = "navigation/breadcrumb/breadcrumb.rs"]
pub mod breadcrumb;
#[path = "forms/button/button.rs"]
pub mod button;
#[path = "display/card/card.rs"]
pub mod card;
#[path = "display/chart/chart.rs"]
pub mod chart;
#[path = "forms/checkbox_group/checkbox_group.rs"]
pub mod checkbox_group;
#[path = "forms/choice/choice.rs"]
pub mod choice;
#[path = "display/code_block/code_block.rs"]
pub mod code_block;
#[path = "forms/combobox/combobox.rs"]
pub mod combobox;
#[path = "overlays/command_menu/command_menu.rs"]
pub mod command_menu;
#[path = "overlays/confirm_dialog/confirm_dialog.rs"]
pub mod confirm_dialog;
#[path = "display/data_table/data_table.rs"]
pub mod data_table;
#[path = "forms/date_picker/date_picker.rs"]
pub mod date_picker;
#[path = "forms/date_range/date_range.rs"]
pub mod date_range;
#[path = "overlays/dialog/dialog.rs"]
pub mod dialog;
#[path = "display/disclosure/disclosure.rs"]
pub mod disclosure;
#[path = "overlays/drawer/drawer.rs"]
pub mod drawer;
#[path = "display/empty_state/empty_state.rs"]
pub mod empty_state;
#[path = "forms/field/field.rs"]
pub mod field;
#[path = "forms/file_drop/file_drop.rs"]
pub mod file_drop;
#[path = "display/icon/icon.rs"]
pub mod icon;
#[path = "display/kbd/kbd.rs"]
pub mod kbd;
#[path = "display/key_value/key_value.rs"]
pub mod key_value;
#[path = "display/list_item/list_item.rs"]
pub mod list_item;
#[path = "display/log_view/log_view.rs"]
pub mod log_view;
#[path = "overlays/menu/menu.rs"]
pub mod menu;
#[path = "display/meter/meter.rs"]
pub mod meter;
#[path = "forms/multi_select/multi_select.rs"]
pub mod multi_select;
#[path = "display/notice/notice.rs"]
pub mod notice;
#[path = "forms/one_time_code/one_time_code.rs"]
pub mod one_time_code;
#[path = "navigation/page_head/page_head.rs"]
pub mod page_head;
#[path = "navigation/pagination/pagination.rs"]
pub mod pagination;
#[path = "forms/permission_grid/permission_grid.rs"]
pub mod permission_grid;
#[path = "overlays/popover/popover.rs"]
pub mod popover;
#[path = "forms/save_bar/save_bar.rs"]
pub mod save_bar;
#[path = "forms/schedule_field/schedule_field.rs"]
pub mod schedule_field;
#[path = "forms/search_field/search_field.rs"]
pub mod search_field;
#[path = "navigation/sidebar/sidebar.rs"]
pub mod sidebar;
#[path = "forms/slider/slider.rs"]
pub mod slider;
#[path = "display/stat/stat.rs"]
pub mod stat;
#[path = "forms/stepper/stepper.rs"]
pub mod stepper;
#[path = "display/steps/steps.rs"]
pub mod steps;
#[path = "display/table/table.rs"]
pub mod table;
#[path = "navigation/tabs/tabs.rs"]
pub mod tabs;
#[path = "display/tag/tag.rs"]
pub mod tag;
#[path = "overlays/toast/toast.rs"]
pub mod toast;
#[path = "overlays/tooltip/tooltip.rs"]
pub mod tooltip;
#[path = "navigation/top_bar/top_bar.rs"]
pub mod top_bar;
#[path = "display/uptime_bar/uptime_bar.rs"]
pub mod uptime_bar;

/// Every stylesheet and script, in the order they apply.
#[rustfmt::skip]
pub const PARTS: &[Part] = &[
    Part { name: "base", css: include_str!("base.css"), js: include_str!("base.js") },
    Part { name: "app_shell", css: include_str!("navigation/app_shell/app_shell.css"), js: include_str!("navigation/app_shell/app_shell.js") },
    Part { name: "avatar", css: include_str!("display/avatar/avatar.css"), js: "" },
    Part { name: "badge", css: include_str!("display/badge/badge.css"), js: "" },
    Part { name: "breadcrumb", css: include_str!("navigation/breadcrumb/breadcrumb.css"), js: "" },
    Part { name: "button", css: include_str!("forms/button/button.css"), js: "" },
    Part { name: "card", css: include_str!("display/card/card.css"), js: "" },
    Part { name: "chart", css: include_str!("display/chart/chart.css"), js: "" },
    Part { name: "checkbox_group", css: include_str!("forms/checkbox_group/checkbox_group.css"), js: include_str!("forms/checkbox_group/checkbox_group.js") },
    Part { name: "choice", css: include_str!("forms/choice/choice.css"), js: "" },
    Part { name: "code_block", css: include_str!("display/code_block/code_block.css"), js: include_str!("display/code_block/code_block.js") },
    Part { name: "combobox", css: include_str!("forms/combobox/combobox.css"), js: include_str!("forms/combobox/combobox.js") },
    Part { name: "command_menu", css: include_str!("overlays/command_menu/command_menu.css"), js: include_str!("overlays/command_menu/command_menu.js") },
    Part { name: "confirm_dialog", css: include_str!("overlays/confirm_dialog/confirm_dialog.css"), js: include_str!("overlays/confirm_dialog/confirm_dialog.js") },
    Part { name: "data_table", css: include_str!("display/data_table/data_table.css"), js: include_str!("display/data_table/data_table.js") },
    Part { name: "date_picker", css: include_str!("forms/date_picker/date_picker.css"), js: include_str!("forms/date_picker/date_picker.js") },
    Part { name: "date_range", css: include_str!("forms/date_range/date_range.css"), js: include_str!("forms/date_range/date_range.js") },
    Part { name: "dialog", css: include_str!("overlays/dialog/dialog.css"), js: include_str!("overlays/dialog/dialog.js") },
    Part { name: "disclosure", css: include_str!("display/disclosure/disclosure.css"), js: "" },
    Part { name: "drawer", css: include_str!("overlays/drawer/drawer.css"), js: "" },
    Part { name: "empty_state", css: include_str!("display/empty_state/empty_state.css"), js: "" },
    Part { name: "field", css: include_str!("forms/field/field.css"), js: include_str!("forms/field/field.js") },
    Part { name: "file_drop", css: include_str!("forms/file_drop/file_drop.css"), js: include_str!("forms/file_drop/file_drop.js") },
    Part { name: "icon", css: include_str!("display/icon/icon.css"), js: "" },
    Part { name: "kbd", css: include_str!("display/kbd/kbd.css"), js: "" },
    Part { name: "key_value", css: include_str!("display/key_value/key_value.css"), js: "" },
    Part { name: "list_item", css: include_str!("display/list_item/list_item.css"), js: "" },
    Part { name: "log_view", css: include_str!("display/log_view/log_view.css"), js: include_str!("display/log_view/log_view.js") },
    Part { name: "menu", css: include_str!("overlays/menu/menu.css"), js: include_str!("overlays/menu/menu.js") },
    Part { name: "meter", css: include_str!("display/meter/meter.css"), js: "" },
    Part { name: "multi_select", css: include_str!("forms/multi_select/multi_select.css"), js: include_str!("forms/multi_select/multi_select.js") },
    Part { name: "notice", css: include_str!("display/notice/notice.css"), js: "" },
    Part { name: "one_time_code", css: include_str!("forms/one_time_code/one_time_code.css"), js: include_str!("forms/one_time_code/one_time_code.js") },
    Part { name: "page_head", css: include_str!("navigation/page_head/page_head.css"), js: "" },
    Part { name: "pagination", css: include_str!("navigation/pagination/pagination.css"), js: "" },
    Part { name: "permission_grid", css: include_str!("forms/permission_grid/permission_grid.css"), js: include_str!("forms/permission_grid/permission_grid.js") },
    Part { name: "popover", css: include_str!("overlays/popover/popover.css"), js: include_str!("overlays/popover/popover.js") },
    Part { name: "save_bar", css: include_str!("forms/save_bar/save_bar.css"), js: include_str!("forms/save_bar/save_bar.js") },
    Part { name: "schedule_field", css: include_str!("forms/schedule_field/schedule_field.css"), js: include_str!("forms/schedule_field/schedule_field.js") },
    Part { name: "search_field", css: include_str!("forms/search_field/search_field.css"), js: "" },
    Part { name: "sidebar", css: include_str!("navigation/sidebar/sidebar.css"), js: include_str!("navigation/sidebar/sidebar.js") },
    Part { name: "slider", css: include_str!("forms/slider/slider.css"), js: include_str!("forms/slider/slider.js") },
    Part { name: "stat", css: include_str!("display/stat/stat.css"), js: "" },
    Part { name: "stepper", css: include_str!("forms/stepper/stepper.css"), js: include_str!("forms/stepper/stepper.js") },
    Part { name: "steps", css: include_str!("display/steps/steps.css"), js: "" },
    Part { name: "table", css: include_str!("display/table/table.css"), js: "" },
    Part { name: "tabs", css: include_str!("navigation/tabs/tabs.css"), js: include_str!("navigation/tabs/tabs.js") },
    Part { name: "tag", css: include_str!("display/tag/tag.css"), js: "" },
    Part { name: "toast", css: include_str!("overlays/toast/toast.css"), js: include_str!("overlays/toast/toast.js") },
    Part { name: "tooltip", css: include_str!("overlays/tooltip/tooltip.css"), js: include_str!("overlays/tooltip/tooltip.js") },
    Part { name: "top_bar", css: include_str!("navigation/top_bar/top_bar.css"), js: "" },
    Part { name: "uptime_bar", css: include_str!("display/uptime_bar/uptime_bar.css"), js: "" },
];

/// Every component's files, for tools. An app that does not name it does not link it.
#[rustfmt::skip]
pub const SOURCES: &[Source] = &[
    Source { name: "app_shell", dir: "navigation/app_shell/", rust: include_str!("navigation/app_shell/app_shell.rs"), css: include_str!("navigation/app_shell/app_shell.css"), js: include_str!("navigation/app_shell/app_shell.js"), examples: include_str!("navigation/app_shell/examples.rs") },
    Source { name: "avatar", dir: "display/avatar/", rust: include_str!("display/avatar/avatar.rs"), css: include_str!("display/avatar/avatar.css"), js: "", examples: include_str!("display/avatar/examples.rs") },
    Source { name: "badge", dir: "display/badge/", rust: include_str!("display/badge/badge.rs"), css: include_str!("display/badge/badge.css"), js: "", examples: include_str!("display/badge/examples.rs") },
    Source { name: "breadcrumb", dir: "navigation/breadcrumb/", rust: include_str!("navigation/breadcrumb/breadcrumb.rs"), css: include_str!("navigation/breadcrumb/breadcrumb.css"), js: "", examples: include_str!("navigation/breadcrumb/examples.rs") },
    Source { name: "button", dir: "forms/button/", rust: include_str!("forms/button/button.rs"), css: include_str!("forms/button/button.css"), js: "", examples: include_str!("forms/button/examples.rs") },
    Source { name: "card", dir: "display/card/", rust: include_str!("display/card/card.rs"), css: include_str!("display/card/card.css"), js: "", examples: include_str!("display/card/examples.rs") },
    Source { name: "chart", dir: "display/chart/", rust: include_str!("display/chart/chart.rs"), css: include_str!("display/chart/chart.css"), js: "", examples: include_str!("display/chart/examples.rs") },
    Source { name: "checkbox_group", dir: "forms/checkbox_group/", rust: include_str!("forms/checkbox_group/checkbox_group.rs"), css: include_str!("forms/checkbox_group/checkbox_group.css"), js: include_str!("forms/checkbox_group/checkbox_group.js"), examples: include_str!("forms/checkbox_group/examples.rs") },
    Source { name: "choice", dir: "forms/choice/", rust: include_str!("forms/choice/choice.rs"), css: include_str!("forms/choice/choice.css"), js: "", examples: include_str!("forms/choice/examples.rs") },
    Source { name: "code_block", dir: "display/code_block/", rust: include_str!("display/code_block/code_block.rs"), css: include_str!("display/code_block/code_block.css"), js: include_str!("display/code_block/code_block.js"), examples: include_str!("display/code_block/examples.rs") },
    Source { name: "combobox", dir: "forms/combobox/", rust: include_str!("forms/combobox/combobox.rs"), css: include_str!("forms/combobox/combobox.css"), js: include_str!("forms/combobox/combobox.js"), examples: include_str!("forms/combobox/examples.rs") },
    Source { name: "command_menu", dir: "overlays/command_menu/", rust: include_str!("overlays/command_menu/command_menu.rs"), css: include_str!("overlays/command_menu/command_menu.css"), js: include_str!("overlays/command_menu/command_menu.js"), examples: include_str!("overlays/command_menu/examples.rs") },
    Source { name: "confirm_dialog", dir: "overlays/confirm_dialog/", rust: include_str!("overlays/confirm_dialog/confirm_dialog.rs"), css: include_str!("overlays/confirm_dialog/confirm_dialog.css"), js: include_str!("overlays/confirm_dialog/confirm_dialog.js"), examples: include_str!("overlays/confirm_dialog/examples.rs") },
    Source { name: "data_table", dir: "display/data_table/", rust: include_str!("display/data_table/data_table.rs"), css: include_str!("display/data_table/data_table.css"), js: include_str!("display/data_table/data_table.js"), examples: include_str!("display/data_table/examples.rs") },
    Source { name: "date_picker", dir: "forms/date_picker/", rust: include_str!("forms/date_picker/date_picker.rs"), css: include_str!("forms/date_picker/date_picker.css"), js: include_str!("forms/date_picker/date_picker.js"), examples: include_str!("forms/date_picker/examples.rs") },
    Source { name: "date_range", dir: "forms/date_range/", rust: include_str!("forms/date_range/date_range.rs"), css: include_str!("forms/date_range/date_range.css"), js: include_str!("forms/date_range/date_range.js"), examples: include_str!("forms/date_range/examples.rs") },
    Source { name: "dialog", dir: "overlays/dialog/", rust: include_str!("overlays/dialog/dialog.rs"), css: include_str!("overlays/dialog/dialog.css"), js: include_str!("overlays/dialog/dialog.js"), examples: include_str!("overlays/dialog/examples.rs") },
    Source { name: "disclosure", dir: "display/disclosure/", rust: include_str!("display/disclosure/disclosure.rs"), css: include_str!("display/disclosure/disclosure.css"), js: "", examples: include_str!("display/disclosure/examples.rs") },
    Source { name: "drawer", dir: "overlays/drawer/", rust: include_str!("overlays/drawer/drawer.rs"), css: include_str!("overlays/drawer/drawer.css"), js: "", examples: include_str!("overlays/drawer/examples.rs") },
    Source { name: "empty_state", dir: "display/empty_state/", rust: include_str!("display/empty_state/empty_state.rs"), css: include_str!("display/empty_state/empty_state.css"), js: "", examples: include_str!("display/empty_state/examples.rs") },
    Source { name: "field", dir: "forms/field/", rust: include_str!("forms/field/field.rs"), css: include_str!("forms/field/field.css"), js: include_str!("forms/field/field.js"), examples: include_str!("forms/field/examples.rs") },
    Source { name: "file_drop", dir: "forms/file_drop/", rust: include_str!("forms/file_drop/file_drop.rs"), css: include_str!("forms/file_drop/file_drop.css"), js: include_str!("forms/file_drop/file_drop.js"), examples: include_str!("forms/file_drop/examples.rs") },
    Source { name: "icon", dir: "display/icon/", rust: include_str!("display/icon/icon.rs"), css: include_str!("display/icon/icon.css"), js: "", examples: include_str!("display/icon/examples.rs") },
    Source { name: "kbd", dir: "display/kbd/", rust: include_str!("display/kbd/kbd.rs"), css: include_str!("display/kbd/kbd.css"), js: "", examples: include_str!("display/kbd/examples.rs") },
    Source { name: "key_value", dir: "display/key_value/", rust: include_str!("display/key_value/key_value.rs"), css: include_str!("display/key_value/key_value.css"), js: "", examples: include_str!("display/key_value/examples.rs") },
    Source { name: "list_item", dir: "display/list_item/", rust: include_str!("display/list_item/list_item.rs"), css: include_str!("display/list_item/list_item.css"), js: "", examples: include_str!("display/list_item/examples.rs") },
    Source { name: "log_view", dir: "display/log_view/", rust: include_str!("display/log_view/log_view.rs"), css: include_str!("display/log_view/log_view.css"), js: include_str!("display/log_view/log_view.js"), examples: include_str!("display/log_view/examples.rs") },
    Source { name: "menu", dir: "overlays/menu/", rust: include_str!("overlays/menu/menu.rs"), css: include_str!("overlays/menu/menu.css"), js: include_str!("overlays/menu/menu.js"), examples: include_str!("overlays/menu/examples.rs") },
    Source { name: "meter", dir: "display/meter/", rust: include_str!("display/meter/meter.rs"), css: include_str!("display/meter/meter.css"), js: "", examples: include_str!("display/meter/examples.rs") },
    Source { name: "multi_select", dir: "forms/multi_select/", rust: include_str!("forms/multi_select/multi_select.rs"), css: include_str!("forms/multi_select/multi_select.css"), js: include_str!("forms/multi_select/multi_select.js"), examples: include_str!("forms/multi_select/examples.rs") },
    Source { name: "notice", dir: "display/notice/", rust: include_str!("display/notice/notice.rs"), css: include_str!("display/notice/notice.css"), js: "", examples: include_str!("display/notice/examples.rs") },
    Source { name: "one_time_code", dir: "forms/one_time_code/", rust: include_str!("forms/one_time_code/one_time_code.rs"), css: include_str!("forms/one_time_code/one_time_code.css"), js: include_str!("forms/one_time_code/one_time_code.js"), examples: include_str!("forms/one_time_code/examples.rs") },
    Source { name: "page_head", dir: "navigation/page_head/", rust: include_str!("navigation/page_head/page_head.rs"), css: include_str!("navigation/page_head/page_head.css"), js: "", examples: include_str!("navigation/page_head/examples.rs") },
    Source { name: "pagination", dir: "navigation/pagination/", rust: include_str!("navigation/pagination/pagination.rs"), css: include_str!("navigation/pagination/pagination.css"), js: "", examples: include_str!("navigation/pagination/examples.rs") },
    Source { name: "permission_grid", dir: "forms/permission_grid/", rust: include_str!("forms/permission_grid/permission_grid.rs"), css: include_str!("forms/permission_grid/permission_grid.css"), js: include_str!("forms/permission_grid/permission_grid.js"), examples: include_str!("forms/permission_grid/examples.rs") },
    Source { name: "popover", dir: "overlays/popover/", rust: include_str!("overlays/popover/popover.rs"), css: include_str!("overlays/popover/popover.css"), js: include_str!("overlays/popover/popover.js"), examples: include_str!("overlays/popover/examples.rs") },
    Source { name: "save_bar", dir: "forms/save_bar/", rust: include_str!("forms/save_bar/save_bar.rs"), css: include_str!("forms/save_bar/save_bar.css"), js: include_str!("forms/save_bar/save_bar.js"), examples: include_str!("forms/save_bar/examples.rs") },
    Source { name: "schedule_field", dir: "forms/schedule_field/", rust: include_str!("forms/schedule_field/schedule_field.rs"), css: include_str!("forms/schedule_field/schedule_field.css"), js: include_str!("forms/schedule_field/schedule_field.js"), examples: include_str!("forms/schedule_field/examples.rs") },
    Source { name: "search_field", dir: "forms/search_field/", rust: include_str!("forms/search_field/search_field.rs"), css: include_str!("forms/search_field/search_field.css"), js: "", examples: include_str!("forms/search_field/examples.rs") },
    Source { name: "sidebar", dir: "navigation/sidebar/", rust: include_str!("navigation/sidebar/sidebar.rs"), css: include_str!("navigation/sidebar/sidebar.css"), js: include_str!("navigation/sidebar/sidebar.js"), examples: include_str!("navigation/sidebar/examples.rs") },
    Source { name: "slider", dir: "forms/slider/", rust: include_str!("forms/slider/slider.rs"), css: include_str!("forms/slider/slider.css"), js: include_str!("forms/slider/slider.js"), examples: include_str!("forms/slider/examples.rs") },
    Source { name: "stat", dir: "display/stat/", rust: include_str!("display/stat/stat.rs"), css: include_str!("display/stat/stat.css"), js: "", examples: include_str!("display/stat/examples.rs") },
    Source { name: "stepper", dir: "forms/stepper/", rust: include_str!("forms/stepper/stepper.rs"), css: include_str!("forms/stepper/stepper.css"), js: include_str!("forms/stepper/stepper.js"), examples: include_str!("forms/stepper/examples.rs") },
    Source { name: "steps", dir: "display/steps/", rust: include_str!("display/steps/steps.rs"), css: include_str!("display/steps/steps.css"), js: "", examples: include_str!("display/steps/examples.rs") },
    Source { name: "table", dir: "display/table/", rust: include_str!("display/table/table.rs"), css: include_str!("display/table/table.css"), js: "", examples: include_str!("display/table/examples.rs") },
    Source { name: "tabs", dir: "navigation/tabs/", rust: include_str!("navigation/tabs/tabs.rs"), css: include_str!("navigation/tabs/tabs.css"), js: include_str!("navigation/tabs/tabs.js"), examples: include_str!("navigation/tabs/examples.rs") },
    Source { name: "tag", dir: "display/tag/", rust: include_str!("display/tag/tag.rs"), css: include_str!("display/tag/tag.css"), js: "", examples: include_str!("display/tag/examples.rs") },
    Source { name: "toast", dir: "overlays/toast/", rust: include_str!("overlays/toast/toast.rs"), css: include_str!("overlays/toast/toast.css"), js: include_str!("overlays/toast/toast.js"), examples: include_str!("overlays/toast/examples.rs") },
    Source { name: "tooltip", dir: "overlays/tooltip/", rust: include_str!("overlays/tooltip/tooltip.rs"), css: include_str!("overlays/tooltip/tooltip.css"), js: include_str!("overlays/tooltip/tooltip.js"), examples: include_str!("overlays/tooltip/examples.rs") },
    Source { name: "top_bar", dir: "navigation/top_bar/", rust: include_str!("navigation/top_bar/top_bar.rs"), css: include_str!("navigation/top_bar/top_bar.css"), js: "", examples: include_str!("navigation/top_bar/examples.rs") },
    Source { name: "uptime_bar", dir: "display/uptime_bar/", rust: include_str!("display/uptime_bar/uptime_bar.rs"), css: include_str!("display/uptime_bar/uptime_bar.css"), js: "", examples: include_str!("display/uptime_bar/examples.rs") },
];
