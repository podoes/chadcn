//! The states of `notice` in the gallery, by name.

use chadcn_components::button::{Button, Size, Variant};
use chadcn_components::notice::{Notice, Tone};
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("tones", tones), ("floating", floating), ("long", long)];

fn tones() -> Markup {
    column(&html! {
        (Notice::new("A new version of podkit is ready."))
        (Notice::new("Deploy finished. The new version is serving.").tone(Tone::Success))
        (Notice::new("The certificate for api.chiko.dev expires in 3 days.").tone(Tone::Warning))
        (Notice::new("Deploy failed: image pull timed out.").tone(Tone::Danger))
    })
}

fn floating() -> Markup {
    html! {
        div {
            (Notice::new("Pick an app to connect to postgres").floating()
                .action(Button::new("Cancel").variant(Variant::Ghost).size(Size::Small).render()))
        }
    }
}

fn long() -> Markup {
    column(&html! {
        (Notice::new(
            "registry.internal.example.com/a-team-with-a-very-long-name/an-image-with-an-even-longer-name:sha256-9f3c2ab0d1e4 could not be pulled.",
        ).tone(Tone::Danger))
    })
}
