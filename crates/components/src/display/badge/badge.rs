//! A status word with a small mark. Every tone has its own shape as well as its colour.
//!
//! ## Use when
//! - Marking something with its status, such as a failed deploy or server: running,
//!   deploying, failed, stopped.
//!
//! ## Use instead
//! - Something that can be pressed: use [`Button`](super::button::Button).
//! - News that something just happened: use [`Toast`](super::toast::Toast).
//!
//! ## Accessibility
//! - The status is always written as text; colour and shape only repeat it.
//!
//! ## Examples
//! ```
//! use chadcn_components::badge::{Badge, Tone};
//! use maud::Render;
//!
//! let running = Badge::new("Running").tone(Tone::Success);
//! assert!(running.render().into_string().contains("Running"));
//! ```
//! ```
//! use chadcn_components::badge::Badge;
//! use maud::Render;
//!
//! let version = Badge::new("v1.4.2").plain();
//! assert!(version.render().into_string().contains("cn-badge-plain"));
//! ```

use chadcn::{Attributes, Attrs, Tag};
use maud::Render;

/// What the status means.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// Stopped or unknown: a hollow dot.
    #[default]
    Neutral,
    /// Running or healthy: a filled dot.
    Success,
    /// Deploying, degraded or pending: an open ring.
    Warning,
    /// Failed: a diamond.
    Danger,
    /// Selected or new: a square.
    Action,
    /// Waiting on something outside the app, such as a DNS record: a dashed ring.
    Waiting,
    /// Cannot be talked to: a triangle.
    Unreachable,
}

impl Tone {
    const fn class(self) -> &'static str {
        match self {
            Self::Neutral => "",
            Self::Success => "cn-badge-success",
            Self::Warning => "cn-badge-warning",
            Self::Danger => "cn-badge-danger",
            Self::Action => "cn-badge-action",
            Self::Waiting => "cn-badge-waiting",
            Self::Unreachable => "cn-badge-unreachable",
        }
    }
}

/// A status word.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Badge<'a> {
    text: &'a str,
    tone: Tone,
    plain: bool,
    busy: bool,
    attrs: Attrs,
}

impl<'a> Badge<'a> {
    /// A neutral badge.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            tone: Tone::default(),
            plain: false,
            busy: false,
            attrs: Attrs::default(),
        }
    }

    /// What the status means.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// No mark and a quiet fill, for things like a version number. A tone tints the fill.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// The mark turns: the work behind it is running now.
    pub fn busy(mut self) -> Self {
        self.busy = true;
        self
    }
}

impl Attributes for Badge<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Badge<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "span").attr("data-ui", "badge").finish(
            &[
                "cn-badge",
                self.tone.class(),
                if self.plain { "cn-badge-plain" } else { "" },
                if self.busy { "cn-badge-busy" } else { "" },
            ],
            &self.attrs,
        );
        self.text.render_to(out);
        out.push_str("</span>");
    }
}
