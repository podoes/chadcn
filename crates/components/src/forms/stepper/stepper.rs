//! A stepper: a small whole number with minus and plus buttons.
//!
//! ## Use when
//! - Someone counts something small, or increases and decreases it step by step: copies
//!   of an app, replicas, days to keep.
//!
//! ## Use instead
//! - A rough amount in a wide range: use [`Slider`](super::slider::Slider).
//! - A port or another number nobody steps through: use [`Input`](super::field::Input).
//!
//! ## Accessibility
//! - A native number input: it can be typed in, and Up and Down change it.
//! - It cannot be built without a [`Label`]; the buttons are named after it and the new
//!   value is announced when one is pressed.
//! - At an end the button says it is unavailable and keeps the focus.
//! - A typed number outside the range is moved into it. Without script the buttons are
//!   not shown and the browser checks the range when the form is sent.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::stepper::Stepper;
//! use maud::Render;
//!
//! let copies = Stepper::new(Label("Copies"), "copies")
//!     .min(1)
//!     .max(8)
//!     .value(2)
//!     .flag("data-bind:copies");
//! assert!(copies.render().into_string().contains("aria-label=\"Increase Copies\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::stepper::Stepper;
//! use maud::Render;
//!
//! let days = Stepper::new(Label("Days to keep"), "keep").step(7).min(7);
//! assert!(days.render().into_string().contains("value=\"7\""));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;
use super::icon::{self, Icon};

/// A number input between two buttons. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Stepper<'a> {
    frame: Frame<'a>,
    min: Option<i64>,
    max: Option<i64>,
    step: u32,
    value: Option<i64>,
    attrs: Attrs,
}

impl<'a> Stepper<'a> {
    /// Without limits, in steps of 1, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            min: None,
            max: None,
            step: 1,
            value: None,
            attrs: Attrs::default(),
        }
    }

    /// The smallest number.
    pub fn min(mut self, min: i64) -> Self {
        self.min = Some(min);
        self
    }

    /// The largest number.
    pub fn max(mut self, max: i64) -> Self {
        self.max = Some(max);
        self
    }

    /// How much a button adds or takes; 0 counts as 1.
    pub fn step(mut self, step: u32) -> Self {
        self.step = step;
        self
    }

    /// The number it starts with; `min`, or 0, without it.
    pub fn value(mut self, value: i64) -> Self {
        self.value = Some(value);
        self
    }

    /// The control's id, when the name is not unique on the page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.frame.id = Some(id);
        self
    }

    /// Muted text under the control. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }

    /// The error the server found; `None` when the value is fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    fn button(&self, out: &mut String, verb: &str, by: i8, icon: Icon, at_end: bool) {
        Tag::open(out, "button")
            .attr("type", "button")
            .attr("data-cn-step", by)
            .attr("aria-label", format_args!("{verb} {}", self.frame.label.0))
            .attr("aria-controls", self.frame.id())
            .maybe("aria-disabled", at_end.then_some("true"))
            .flag("disabled", self.frame.disabled)
            .finish(&["cn-stepper-button"], &Attrs::default());
        icon.render_to(out);
        out.push_str("</button>");
    }
}

impl Attributes for Stepper<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Stepper<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let value = self.value.or(self.min).unwrap_or(0);
        Tag::open(out, "div")
            .attr("data-ui", "stepper")
            .finish(&["cn-field"], &Attrs::default());
        out.push_str("<div class=\"cn-stepper-row\">");
        Tag::open(out, "label")
            .attr("for", frame.id())
            .finish(&["cn-label"], &Attrs::default());
        frame.label.0.render_to(out);
        out.push_str("</label><div class=\"cn-stepper\">");
        let at_min = self.min.is_some_and(|min| value <= min);
        self.button(out, "Decrease", -1, icon::MINUS, at_min);
        Tag::open(out, "input")
            .attr("id", frame.id())
            .attr("name", frame.name)
            .attr("type", "number")
            .attr("inputmode", "numeric")
            .maybe("min", self.min)
            .maybe("max", self.max)
            .attr("step", self.step.max(1))
            .attr("value", value)
            .maybe("aria-describedby", frame.described_by())
            .maybe("aria-invalid", frame.invalid())
            .flag("disabled", frame.disabled)
            .finish(&["cn-stepper-input"], &self.attrs);
        let at_max = self.max.is_some_and(|max| value >= max);
        self.button(out, "Increase", 1, icon::PLUS, at_max);
        out.push_str("<span class=\"cn-sr\" role=\"status\"></span></div></div>");
        frame.messages(out);
        out.push_str("</div>");
    }
}
