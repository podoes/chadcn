// Written by build.rs from the folders of `src`. Do not edit.

use chadcn::Part;

use crate::Source;

#[path = "badge.rs"]
pub mod badge;
#[path = "forms/button/button.rs"]
pub mod button;
#[path = "card.rs"]
pub mod card;
#[path = "choice.rs"]
pub mod choice;
#[path = "overlays/dialog/dialog.rs"]
pub mod dialog;
#[path = "empty_state.rs"]
pub mod empty_state;
#[path = "forms/field/field.rs"]
pub mod field;
#[path = "icon.rs"]
pub mod icon;
#[path = "menu.rs"]
pub mod menu;
#[path = "table.rs"]
pub mod table;
#[path = "tabs.rs"]
pub mod tabs;
#[path = "toast.rs"]
pub mod toast;
#[path = "tooltip.rs"]
pub mod tooltip;

/// Every stylesheet and script, in the order they apply.
#[rustfmt::skip]
pub const PARTS: &[Part] = &[
    Part { name: "base", css: include_str!("base.css"), js: include_str!("base.js") },
    Part { name: "badge", css: include_str!("badge.css"), js: "" },
    Part { name: "button", css: include_str!("forms/button/button.css"), js: "" },
    Part { name: "card", css: include_str!("card.css"), js: "" },
    Part { name: "choice", css: include_str!("choice.css"), js: "" },
    Part { name: "dialog", css: include_str!("overlays/dialog/dialog.css"), js: include_str!("overlays/dialog/dialog.js") },
    Part { name: "empty_state", css: include_str!("empty_state.css"), js: "" },
    Part { name: "field", css: include_str!("forms/field/field.css"), js: include_str!("forms/field/field.js") },
    Part { name: "icon", css: include_str!("icon.css"), js: "" },
    Part { name: "menu", css: include_str!("menu.css"), js: include_str!("menu.js") },
    Part { name: "table", css: include_str!("table.css"), js: "" },
    Part { name: "tabs", css: include_str!("tabs.css"), js: include_str!("tabs.js") },
    Part { name: "toast", css: include_str!("toast.css"), js: include_str!("toast.js") },
    Part { name: "tooltip", css: include_str!("tooltip.css"), js: include_str!("tooltip.js") },
];

/// Every component's files, for tools. An app that does not name it does not link it.
#[rustfmt::skip]
pub const SOURCES: &[Source] = &[
    Source { name: "badge", dir: "", rust: include_str!("badge.rs"), css: include_str!("badge.css"), js: "", examples: "" },
    Source { name: "button", dir: "forms/button/", rust: include_str!("forms/button/button.rs"), css: include_str!("forms/button/button.css"), js: "", examples: include_str!("forms/button/examples.rs") },
    Source { name: "card", dir: "", rust: include_str!("card.rs"), css: include_str!("card.css"), js: "", examples: "" },
    Source { name: "choice", dir: "", rust: include_str!("choice.rs"), css: include_str!("choice.css"), js: "", examples: "" },
    Source { name: "dialog", dir: "overlays/dialog/", rust: include_str!("overlays/dialog/dialog.rs"), css: include_str!("overlays/dialog/dialog.css"), js: include_str!("overlays/dialog/dialog.js"), examples: include_str!("overlays/dialog/examples.rs") },
    Source { name: "empty_state", dir: "", rust: include_str!("empty_state.rs"), css: include_str!("empty_state.css"), js: "", examples: "" },
    Source { name: "field", dir: "forms/field/", rust: include_str!("forms/field/field.rs"), css: include_str!("forms/field/field.css"), js: include_str!("forms/field/field.js"), examples: include_str!("forms/field/examples.rs") },
    Source { name: "icon", dir: "", rust: include_str!("icon.rs"), css: include_str!("icon.css"), js: "", examples: "" },
    Source { name: "menu", dir: "", rust: include_str!("menu.rs"), css: include_str!("menu.css"), js: include_str!("menu.js"), examples: "" },
    Source { name: "table", dir: "", rust: include_str!("table.rs"), css: include_str!("table.css"), js: "", examples: "" },
    Source { name: "tabs", dir: "", rust: include_str!("tabs.rs"), css: include_str!("tabs.css"), js: include_str!("tabs.js"), examples: "" },
    Source { name: "toast", dir: "", rust: include_str!("toast.rs"), css: include_str!("toast.css"), js: include_str!("toast.js"), examples: "" },
    Source { name: "tooltip", dir: "", rust: include_str!("tooltip.rs"), css: include_str!("tooltip.css"), js: include_str!("tooltip.js"), examples: "" },
];
