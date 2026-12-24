//! The states of `tooltip` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::button::IconButton;
use chadcn_components::icon;
use chadcn_components::tooltip::Tooltip;
use maud::{Markup, Render};

use crate::states::{Example, row};

pub(crate) const STATES: &[Example] = &[("closed", tooltip), ("open", tooltip_open)];

fn tip(id: &'static str, label: &'static str) -> Markup {
    row(&Tooltip::new(
        Id::new(id),
        label,
        IconButton::new(Label(label), icon::COPY)
            .flag("data-gallery-focus")
            .render(),
    )
    .render())
}

fn tooltip() -> Markup {
    tip("tip-copy", "Copy connection string")
}

fn tooltip_open() -> Markup {
    tip("tip-copy-open", "Copy webhook URL")
}
