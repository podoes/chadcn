// Written by build.rs from the folders of `src`. Do not edit.

use maud::Markup;

#[path = "../../src/forms/button/examples.rs"]
mod button;
#[path = "../../src/overlays/dialog/examples.rs"]
mod dialog;
#[path = "../../src/forms/field/examples.rs"]
mod field;

/// The states each component folder brings.
#[rustfmt::skip]
#[allow(clippy::type_complexity, reason = "a table")]
pub(crate) const FOLDERS: &[(&str, &[(&str, fn() -> Markup)])] = &[
    ("button", button::STATES),
    ("dialog", dialog::STATES),
    ("field", field::STATES),
];
