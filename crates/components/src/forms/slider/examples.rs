//! The states of `slider` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::slider::Slider;
use maud::{Markup, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", sliders),
    ("disabled", slider_disabled),
    ("error", slider_error),
    ("focus", slider_focus),
];

fn memory(name: &'static str) -> Slider<'static> {
    Slider::new(Label("Memory limit"), name)
        .min(64)
        .max(2048)
        .step(64)
        .value(512)
        .unit("MB")
        .ends("64 MB", "2 GB")
}

fn sliders() -> Markup {
    column(&html! {
        (memory("memory"))
        (Slider::new(Label("Volume"), "volume").value(100).help("Of the notification sound."))
        (Slider::new(Label("Replicas kept warm"), "warm").max(8))
    })
}

fn slider_disabled() -> Markup {
    column(&html! { (memory("memory-off").disabled(true).help("The plan fixes it.")) })
}

fn slider_error() -> Markup {
    column(&html! { (memory("memory-error").error("The server has 256 MB free.")) })
}

fn slider_focus() -> Markup {
    column(&html! { (memory("memory-focus").flag("data-gallery-focus")) })
}
