//! How far a job with named steps has come: one bar for each step.
//!
//! ## Use when
//! - A deploy, an upgrade or a restore makes progress through named stages and one is
//!   running now.
//!
//! ## Use instead
//! - A share of a whole that is known, such as an upload: use
//!   [`Meter`](super::meter::Meter).
//! - Waiting for one thing with no steps: use a loading [`Button`](super::button::Button).
//!
//! ## Accessibility
//! - An ordered list named by its [`Label`]; every step is read with its state.
//! - State is shape as well as colour: done is solid, running is striped, failed is taller
//!   and marked with an icon.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::steps::Steps;
//! use maud::Render;
//!
//! let deploy = Steps::new(Label("Deploying api"))
//!     .step("Clone")
//!     .step("Build")
//!     .step("Start")
//!     .now(2);
//! assert!(deploy.render().into_string().contains("aria-current=\"step\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::steps::Steps;
//! use maud::Render;
//!
//! let broken = Steps::new(Label("Deploying umami")).step("Clone").step("Build").now(2).failed(true);
//! assert!(broken.render().into_string().contains("failed"));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::icon;

/// Named steps and the one that is running. Attributes go on the list.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Steps<'a> {
    label: Label<'a>,
    names: Vec<&'a str>,
    now: usize,
    failed: bool,
    compact: bool,
    attrs: Attrs,
}

impl<'a> Steps<'a> {
    /// No steps yet, with the first one running.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            names: Vec::new(),
            now: 1,
            failed: false,
            compact: false,
            attrs: Attrs::default(),
        }
    }

    /// Adds a step.
    pub fn step(mut self, name: &'a str) -> Self {
        self.names.push(name);
        self
    }

    /// The running step, counted from 1. 0 means none has started; more than there are
    /// means all are done.
    pub fn now(mut self, now: usize) -> Self {
        self.now = now;
        self
    }

    /// The running step failed.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failed = failed;
        self
    }

    /// Bars only, for narrow places; the names are still read out.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
}

impl Attributes for Steps<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Steps<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "ol")
            .attr("data-ui", "steps")
            .attr("aria-label", self.label.0)
            .finish(
                &[
                    "cn-steps",
                    if self.compact { "cn-steps-compact" } else { "" },
                ],
                &self.attrs,
            );
        for (at, name) in self.names.iter().enumerate() {
            let number = at + 1;
            let (class, state) = match number.cmp(&self.now) {
                std::cmp::Ordering::Less => ("cn-step-done", ", done"),
                std::cmp::Ordering::Equal if self.failed => ("cn-step-failed", ", failed"),
                std::cmp::Ordering::Equal => ("cn-step-now", ", running"),
                std::cmp::Ordering::Greater => ("", ", not started"),
            };
            Tag::open(out, "li")
                .maybe("aria-current", (number == self.now).then_some("step"))
                .finish(&["cn-step", class], &Attrs::default());
            out.push_str("<span class=\"cn-step-name\">");
            if self.failed && number == self.now {
                icon::CIRCLE_ALERT.render_to(out);
            }
            name.render_to(out);
            out.push_str("<span class=\"cn-sr\">");
            out.push_str(state);
            out.push_str("</span></span></li>");
        }
        out.push_str("</ol>");
    }
}
