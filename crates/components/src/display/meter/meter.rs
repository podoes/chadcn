//! How full something is: a bar or a small ring against a limit, or one bar cut into who
//! uses what.
//!
//! ## Use when
//! - Usage against a limit: processor, memory, disk or a quota, with levels for warning
//!   and danger.
//! - Who uses the memory or the disk: a [`ShareMeter`] shows each part.
//!
//! ## Use instead
//! - A job going through named steps: use [`Steps`](super::steps::Steps).
//! - A number without a limit: use [`Stat`](super::stat::Stat).
//! - A value someone sets: use [`Slider`](super::slider::Slider).
//!
//! ## Accessibility
//! - A native `<meter>` named by its [`Label`] carries the value and the level.
//! - A warning or danger level adds an icon and a word, so it is never colour alone.
//! - A [`ShareMeter`] lists every part and its amount under the bar.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::meter::Meter;
//! use maud::Render;
//!
//! let memory = Meter::new(Label("Memory"), 460.0)
//!     .limit(512.0, "MB")
//!     .warning_at(400.0)
//!     .danger_at(490.0);
//! let html = memory.render().into_string();
//! assert!(html.contains("460 of 512 MB, Warning"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::meter::ShareMeter;
//! use maud::Render;
//!
//! let memory = ShareMeter::new(Label("Memory by service"))
//!     .total(1024.0)
//!     .unit("MB")
//!     .part("postgres", 380.0)
//!     .part("web", 212.0);
//! assert!(memory.render().into_string().contains("432 MB"));
//! ```

use std::fmt::Write as _;

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Render, html};

use super::icon;

/// The colour of the fill below the warning level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// Something in use: sand.
    #[default]
    Usage,
    /// Something moving right now, such as an upload: the action colour.
    Action,
    /// Set by hand: the value is high.
    Warning,
    /// Set by hand: the value is critical.
    Danger,
}

/// A number with at most two decimals; what is not a number counts as zero.
fn tidy(value: f64) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    // Beyond this there are no decimals to drop, and multiplying could overflow.
    if value.abs() >= 1e15 {
        return value;
    }
    (value * 100.0).round() / 100.0
}

/// `value` as a percentage of `limit`, kept inside the bar.
fn percent(value: f64, limit: f64) -> f64 {
    if limit > 0.0 {
        tidy(value / limit * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    }
}

/// Usage against a limit. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Meter<'a> {
    label: Label<'a>,
    value: f64,
    limit: Option<(f64, &'a str)>,
    warning_at: Option<f64>,
    danger_at: Option<f64>,
    tone: Tone,
    ring: bool,
    text: Option<&'a str>,
    words: Option<(&'a str, &'a str)>,
    attrs: Attrs,
}

impl<'a> Meter<'a> {
    /// A bar showing `value` as a percentage from 0 to 100, unless [`limit`](Self::limit)
    /// says otherwise.
    pub fn new(label: Label<'a>, value: f64) -> Self {
        Self {
            label,
            value,
            limit: None,
            warning_at: None,
            danger_at: None,
            tone: Tone::default(),
            ring: false,
            text: None,
            words: None,
            attrs: Attrs::default(),
        }
    }

    /// The most there can be, and the unit both numbers are in, which may be empty. A value
    /// over it is at the danger level.
    pub fn limit(mut self, limit: f64, unit: &'a str) -> Self {
        self.limit = Some((limit, unit));
        self
    }

    /// The value from which this is a warning.
    pub fn warning_at(mut self, value: f64) -> Self {
        self.warning_at = Some(value);
        self
    }

    /// The value from which this is critical.
    pub fn danger_at(mut self, value: f64) -> Self {
        self.danger_at = Some(value);
        self
    }

    /// The colour when no level is reached.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A small ring with the number beside it, for a row in a list.
    pub fn ring(mut self) -> Self {
        self.ring = true;
        self
    }

    /// The figure in the app's own words, such as "1.5 GB of 4 GB", when the numbers do not
    /// read well as they are.
    pub fn text(mut self, text: &'a str) -> Self {
        self.text = Some(text);
        self
    }

    /// What the warning and the danger level are called instead of "Warning" and
    /// "Critical" or "Over limit".
    pub fn words(mut self, warning: &'a str, danger: &'a str) -> Self {
        self.words = Some((warning, danger));
        self
    }

    /// The class, and the word for a level that needs attention.
    fn level(&self, value: f64) -> (&'static str, &'static str) {
        let over = self.limit.is_some_and(|(limit, _)| value > limit);
        let reached = |at: Option<f64>| at.is_some_and(|at| value >= at);
        let tone = if over || reached(self.danger_at) {
            Tone::Danger
        } else if reached(self.warning_at) && self.tone != Tone::Danger {
            Tone::Warning
        } else {
            self.tone
        };
        match tone {
            Tone::Usage => ("", ""),
            Tone::Action => ("cn-meter-action", ""),
            Tone::Warning => ("cn-meter-warning", "Warning"),
            Tone::Danger if over => ("cn-meter-danger", "Over limit"),
            Tone::Danger => ("cn-meter-danger", "Critical"),
        }
    }
}

impl Attributes for Meter<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Meter<'_> {
    fn render_to(&self, out: &mut String) {
        let value = tidy(self.value);
        let filled = percent(value, self.limit.map_or(100.0, |(limit, _)| limit));
        let (class, mut word) = self.level(value);
        let warning = class == "cn-meter-warning";
        if let Some((warn, danger)) = self.words
            && !word.is_empty()
        {
            word = if warning { warn } else { danger };
        }
        let mut text = String::new();
        // Writing into a String cannot fail.
        let _ = match (self.text, self.limit) {
            (Some(own), _) => write!(text, "{own}"),
            (None, None) => write!(text, "{value}%"),
            (None, Some((limit, ""))) => write!(text, "{value} of {}", tidy(limit)),
            (None, Some((limit, unit))) => write!(text, "{value} of {} {unit}", tidy(limit)),
        };
        Tag::open(out, "div").attr("data-ui", "meter").finish(
            &[
                "cn-meter",
                if self.ring { "cn-meter-ring" } else { "" },
                class,
            ],
            &self.attrs,
        );
        let spoken = if word.is_empty() {
            text.clone()
        } else {
            format!("{text}, {word}")
        };
        let state = html! {
            @if !word.is_empty() {
                span class="cn-meter-level" {
                    (if warning { icon::TRIANGLE_ALERT } else { icon::CIRCLE_ALERT })
                    (word)
                }
            }
        };
        html! {
            meter class="cn-sr" aria-label=(self.label.0) min="0" max="100" value=(filled)
                aria-valuetext=(spoken) { (spoken) }
            @if self.ring {
                svg class="cn-meter-circle" viewBox="0 0 36 36" aria-hidden="true" {
                    circle class="cn-meter-track" cx="18" cy="18" r="15" {}
                    @if filled > 0.0 {
                        circle class="cn-meter-fill" cx="18" cy="18" r="15" pathLength="100"
                            stroke-dasharray={ (filled) " 100" } transform="rotate(-90 18 18)" {}
                    }
                }
                div class="cn-meter-text" aria-hidden="true" {
                    b { (text) }
                    span { (self.label.0) }
                    (state)
                }
            } @else {
                div class="cn-meter-head" aria-hidden="true" {
                    span class="cn-meter-name" { (self.label.0) }
                    span class="cn-meter-value" { (state) span { (text) } }
                }
                svg class="cn-meter-bar" viewBox="0 0 100 1" preserveAspectRatio="none" aria-hidden="true" {
                    rect class="cn-meter-fill" width=(filled) height="1" {}
                }
            }
        }
        .render_to(out);
        out.push_str("</div>");
    }
}

/// Parts shown on their own; the rest are added up.
const SHOWN: usize = 5;

/// One bar cut into who uses what, largest first. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct ShareMeter<'a> {
    label: Label<'a>,
    parts: Vec<(&'a str, f64)>,
    total: Option<f64>,
    unit: &'a str,
    attrs: Attrs,
}

impl<'a> ShareMeter<'a> {
    /// Without parts.
    pub fn new(label: Label<'a>) -> Self {
        Self {
            label,
            parts: Vec::new(),
            total: None,
            unit: "",
            attrs: Attrs::default(),
        }
    }

    /// Adds a part and how much it uses; less than zero counts as zero.
    pub fn part(mut self, name: &'a str, amount: f64) -> Self {
        self.parts.push((name, tidy(amount).max(0.0)));
        self
    }

    /// The whole, to show what is free. Without it the parts fill the bar.
    pub fn total(mut self, total: f64) -> Self {
        self.total = Some(total);
        self
    }

    /// The unit of every amount.
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }
}

impl Attributes for ShareMeter<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for ShareMeter<'_> {
    fn render_to(&self, out: &mut String) {
        const CLASSES: [&str; SHOWN] = [
            "cn-share-1",
            "cn-share-2",
            "cn-share-3",
            "cn-share-4",
            "cn-share-5",
        ];
        let mut parts = self.parts.clone();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        if parts.len() > SHOWN {
            let rest = parts.split_off(SHOWN - 1).iter().map(|p| p.1).sum();
            parts.push(("everything else", rest));
        }
        let used: f64 = parts.iter().map(|p| p.1).sum();
        let total = self.total.map_or(used, tidy);
        let free = tidy(total - used).max(0.0);
        // Parts that add up to more than the whole still fit the bar.
        let whole = total.max(used);
        Tag::open(out, "div")
            .attr("data-ui", "meter")
            .attr("role", "group")
            .attr("aria-label", self.label.0)
            .finish(&["cn-share"], &self.attrs);
        let mut at = 0.0;
        html! {
            svg class="cn-share-bar" viewBox="0 0 100 1" preserveAspectRatio="none" aria-hidden="true" {
                @for ((_, amount), class) in parts.iter().zip(CLASSES) {
                    @let width = percent(*amount, whole);
                    rect class=(class) x=(tidy(at)) width=(width) height="1" {}
                    ({ at += width; "" })
                }
                @if free > 0.0 {
                    rect class="cn-share-free" x=(tidy(at)) width=(percent(free, whole)) height="1" {}
                }
            }
            ul class="cn-share-key" {
                @for ((name, amount), class) in parts.iter().zip(CLASSES) {
                    li {
                        span class={ "cn-share-swatch " (class) } aria-hidden="true" {}
                        span class="cn-share-name" { (name) }
                        span class="cn-share-amount" { (tidy(*amount)) " " (self.unit) }
                    }
                }
                @if free > 0.0 {
                    li {
                        span class="cn-share-swatch cn-share-free" aria-hidden="true" {}
                        span class="cn-share-name" { "free" }
                        span class="cn-share-amount" { (free) " " (self.unit) }
                    }
                }
            }
        }
        .render_to(out);
        out.push_str("</div>");
    }
}
