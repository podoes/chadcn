//! A short message that something just happened, in the bottom right corner.
//!
//! ## Use when
//! - An action finished or failed and the page does not already show it.
//!
//! ## Use instead
//! - A problem with one field: use the field's `error`.
//! - Something that must be answered: use [`Dialog`](super::dialog::Dialog).
//!
//! ## Accessibility
//! - The region is a polite live region; a danger toast is an `alert`.
//! - A toast leaves after 6 seconds, but not while it is pointed at or focused; a danger
//!   toast stays until it is dismissed.
//!
//! ## Examples
//! ```
//! use chadcn_components::toast::{Toast, ToastRegion, Tone};
//! use maud::Render;
//!
//! // Render the empty region once per page, then append toasts into `#cn-toasts`.
//! let region = ToastRegion::new().toast(Toast::new("Deployed").tone(Tone::Success));
//! assert!(region.render().into_string().contains("id=\"cn-toasts\""));
//! ```
//! ```
//! use chadcn_components::toast::{Toast, Tone};
//! use maud::Render;
//!
//! let failed = Toast::new("Deploy failed").description("See the log.").tone(Tone::Danger);
//! assert!(!failed.render().into_string().contains("data-cn-timeout"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Render, html};

use super::button::{IconButton, Size, Variant};
use super::icon;

/// What happened.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// Information.
    #[default]
    Neutral,
    /// It worked.
    Success,
    /// It worked, but look at it.
    Warning,
    /// It failed.
    Danger,
}

/// One message. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Toast<'a> {
    title: &'a str,
    description: Option<&'a str>,
    tone: Tone,
    persist: bool,
    attrs: Attrs,
}

impl<'a> Toast<'a> {
    /// A neutral message.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            tone: Tone::default(),
            persist: false,
            attrs: Attrs::default(),
        }
    }

    /// A second line.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// What happened.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Stays until dismissed.
    pub fn persist(mut self) -> Self {
        self.persist = true;
        self
    }
}

impl Attributes for Toast<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Toast<'_> {
    fn render_to(&self, out: &mut String) {
        let (class, mark, role) = match self.tone {
            Tone::Neutral => ("", icon::INFO, "status"),
            Tone::Success => ("cn-toast-success", icon::CIRCLE_CHECK, "status"),
            Tone::Warning => ("cn-toast-warning", icon::TRIANGLE_ALERT, "status"),
            Tone::Danger => ("cn-toast-danger", icon::CIRCLE_ALERT, "alert"),
        };
        let leaves = !self.persist && self.tone != Tone::Danger;
        Tag::open(out, "div")
            .attr("data-ui", "toast")
            .attr("role", role)
            .maybe("data-cn-timeout", leaves.then_some("6000"))
            .finish(&["cn-toast", class], &self.attrs);
        html! {
            (mark)
            div class="cn-toast-text" {
                strong { (self.title) }
                @if let Some(description) = self.description { span { (description) } }
            }
            (IconButton::new(Label("Dismiss"), icon::X)
                .variant(Variant::Ghost)
                .size(Size::Small)
                .flag("data-cn-dismiss"))
        }
        .render_to(out);
        out.push_str("</div>");
    }
}

/// Where toasts appear: one per page, `id="cn-toasts"`. Attributes go on it.
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct ToastRegion<'a> {
    toasts: Vec<Toast<'a>>,
    id: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> ToastRegion<'a> {
    /// An empty region.
    pub fn new() -> Self {
        Self::default()
    }

    /// A toast already there when the page loads.
    pub fn toast(mut self, toast: Toast<'a>) -> Self {
        self.toasts.push(toast);
        self
    }

    /// Another id than `cn-toasts`, for an app whose server already patches into one.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }
}

impl Attributes for ToastRegion<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for ToastRegion<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "div")
            .attr("data-ui", "toast-region")
            .attr("id", self.id.unwrap_or("cn-toasts"))
            .attr("aria-live", "polite")
            .finish(&["cn-toasts"], &self.attrs);
        for toast in &self.toasts {
            toast.render_to(out);
        }
        out.push_str("</div>");
    }
}
