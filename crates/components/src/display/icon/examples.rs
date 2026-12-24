//! The states of `icon` in the gallery, by name.

use chadcn_components::icon::{self, Icon};
use maud::{Markup, html};

use crate::states::Example;

pub(crate) const STATES: &[Example] = &[("default", icons)];

fn icons() -> Markup {
    const ALL: [(&str, Icon); 15] = [
        ("CHECK", icon::CHECK),
        ("CHEVRON_DOWN", icon::CHEVRON_DOWN),
        ("CIRCLE_ALERT", icon::CIRCLE_ALERT),
        ("CIRCLE_CHECK", icon::CIRCLE_CHECK),
        ("COPY", icon::COPY),
        ("ELLIPSIS", icon::ELLIPSIS),
        ("EYE", icon::EYE),
        ("EYE_OFF", icon::EYE_OFF),
        ("INBOX", icon::INBOX),
        ("INFO", icon::INFO),
        ("PLUS", icon::PLUS),
        ("SEARCH", icon::SEARCH),
        ("TRASH", icon::TRASH),
        ("TRIANGLE_ALERT", icon::TRIANGLE_ALERT),
        ("X", icon::X),
    ];
    html! {
        div class="g-icons" {
            @for (name, icon) in ALL { span { (icon) code { (name) } } }
        }
    }
}
