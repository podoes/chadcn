//! A slider: drag to pick a rough amount, with the value shown beside the label.
//!
//! ## Use when
//! - A rough amount in a range is fine, such as a memory limit or a volume.
//!
//! ## Use instead
//! - A small exact count: use [`Stepper`](super::stepper::Stepper).
//! - Any other exact number: use [`Input`](super::field::Input).
//!
//! ## Accessibility
//! - A native range input: arrow keys, Page Up, Page Down, Home and End change it.
//! - It cannot be built without a [`Label`]. The value and its unit are read as
//!   `aria-valuetext`.
//! - Without script the slider works and submits; only the shown value stays as rendered.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::slider::Slider;
//! use maud::Render;
//!
//! let memory = Slider::new(Label("Memory limit"), "memory")
//!     .min(64)
//!     .max(2048)
//!     .step(64)
//!     .value(512)
//!     .unit("MB")
//!     .flag("data-bind:memory");
//! assert!(memory.render().into_string().contains("aria-valuetext=\"512 MB\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::slider::Slider;
//! use maud::Render;
//!
//! let volume = Slider::new(Label("Volume"), "volume").ends("Quiet", "Loud");
//! assert!(volume.render().into_string().contains("Loud"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;

/// A range input. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Slider<'a> {
    frame: Frame<'a>,
    min: i64,
    max: i64,
    step: u32,
    value: Option<i64>,
    unit: Option<&'a str>,
    ends: Option<(&'a str, &'a str)>,
    attrs: Attrs,
}

impl<'a> Slider<'a> {
    /// From 0 to 100 in steps of 1, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            min: 0,
            max: 100,
            step: 1,
            value: None,
            unit: None,
            ends: None,
            attrs: Attrs::default(),
        }
    }

    /// The left end.
    pub fn min(mut self, min: i64) -> Self {
        self.min = min;
        self
    }

    /// The right end.
    pub fn max(mut self, max: i64) -> Self {
        self.max = max;
        self
    }

    /// The distance between two values; 0 counts as 1.
    pub fn step(mut self, step: u32) -> Self {
        self.step = step;
        self
    }

    /// The value it starts with, moved onto the range and the step; `min` without it.
    pub fn value(mut self, value: i64) -> Self {
        self.value = Some(value);
        self
    }

    /// Shown and read after the value, such as `MB`.
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = Some(unit);
        self
    }

    /// Text under the left and the right end.
    pub fn ends(mut self, from: &'a str, to: &'a str) -> Self {
        self.ends = Some((from, to));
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

    /// The value the browser will show: in the range and a whole number of steps from `min`.
    fn snapped(&self) -> i64 {
        let step = i64::from(self.step.max(1));
        let max = self.max.max(self.min);
        let value = self.value.unwrap_or(self.min).clamp(self.min, max);
        let snapped = self.min + (value - self.min + step / 2) / step * step;
        if snapped > max {
            snapped - step
        } else {
            snapped
        }
    }
}

impl Attributes for Slider<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Slider<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let value = self.snapped();
        let text = match self.unit {
            Some(unit) => format!("{value} {unit}"),
            None => value.to_string(),
        };
        let span = self.max - self.min;
        #[allow(
            clippy::cast_precision_loss,
            reason = "a fill width needs no exactness"
        )]
        let at = if span > 0 {
            (value - self.min) as f64 / span as f64
        } else {
            0.0
        };
        Tag::open(out, "div")
            .attr("data-ui", "slider")
            .finish(&["cn-field", "cn-slider"], &Attrs::default());
        out.push_str("<div class=\"cn-slider-head\">");
        Tag::open(out, "label")
            .attr("for", frame.id())
            .finish(&["cn-label"], &Attrs::default());
        frame.label.0.render_to(out);
        out.push_str("</label>");
        Tag::open(out, "output")
            .attr("for", frame.id())
            // The input announces its value itself.
            .attr("aria-live", "off")
            .maybe("data-unit", self.unit)
            .finish(&["cn-slider-value"], &Attrs::default());
        text.render_to(out);
        out.push_str("</output></div>");
        Tag::open(out, "input")
            .attr("id", frame.id())
            .attr("name", frame.name)
            .attr("type", "range")
            .attr("min", self.min)
            .attr("max", self.max)
            .attr("step", self.step.max(1))
            .attr("value", value)
            .attr("style", format_args!("--cn-slider-at: {at:.4}"))
            .attr("aria-valuetext", &text)
            .maybe("aria-describedby", frame.described_by())
            .maybe("aria-invalid", frame.invalid())
            .flag("disabled", frame.disabled)
            .finish(&["cn-slider-input"], &self.attrs);
        if let Some((from, to)) = self.ends {
            out.push_str("<div class=\"cn-slider-ends\" aria-hidden=\"true\"><span>");
            from.render_to(out);
            out.push_str("</span><span>");
            to.render_to(out);
            out.push_str("</span></div>");
        }
        frame.messages(out);
        out.push_str("</div>");
    }
}
