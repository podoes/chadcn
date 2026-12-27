//! The states of `toast` in the gallery, by name.

use chadcn_components::toast::{Toast, Tone as ToastTone};
use maud::{Markup, html};

use crate::states::Example;

pub(crate) const STATES: &[Example] = &[("tones", toasts)];

fn toasts() -> Markup {
    html! { div class="g-column g-toasts" {
        (Toast::new("Settings saved").persist())
        (Toast::new("Deployed api").description("Live at api.example.com.")
            .tone(ToastTone::Success).persist())
        (Toast::new("Certificate expires soon").description("Renewal runs tonight.")
            .tone(ToastTone::Warning).persist())
        (Toast::new("Deploy failed").description("The health check did not answer within 30 s.")
            .tone(ToastTone::Danger))
    } }
}
