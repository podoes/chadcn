// Written by build.rs from the folders of `src`. Do not edit.

use crate::states::Example;

#[path = "../../src/forms/button/examples.rs"]
mod button;
#[path = "../../src/overlays/dialog/examples.rs"]
mod dialog;
#[path = "../../src/forms/field/examples.rs"]
mod field;

/// The states each component folder brings.
#[rustfmt::skip]
pub(crate) const FOLDERS: &[(&str, &[Example])] = &[
    ("button", button::STATES),
    ("dialog", dialog::STATES),
    ("field", field::STATES),
];
