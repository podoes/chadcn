//! Choices: checkbox, switch, radio cards and the segmented control.
//!
//! ## Use when
//! - `Checkbox` for yes or no in a form that is saved with a button.
//! - `Switch` for a setting that applies at once.
//! - `RadioCards` for one of a few options that each need a sentence.
//! - `Segmented` for one of two to five short options, such as a period or a view.
//!
//! ## Use instead
//! - One of many short options: use [`SelectField`](super::field::SelectField).
//! - An action: use [`Button`](super::button::Button).
//!
//! ## Accessibility
//! - Real checkboxes and radios are underneath, so Space, arrow keys and forms work
//!   without script.
//! - A switch has `role="switch"`.
//! - Radio cards and a segmented control are a `<fieldset>` named by its legend.
//! - Forced colours keep every state visible.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::choice::Switch;
//! use maud::Render;
//!
//! let https = Switch::new(Label("Force HTTPS"), "https")
//!     .checked(true)
//!     .attr("data-on:change", "@post('/https')");
//! assert!(https.render().into_string().contains("role=\"switch\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::choice::RadioCards;
//! use maud::Render;
//!
//! let source = RadioCards::new(Label("Source"), "source")
//!     .card("git", "Git repository", "Build on every push.")
//!     .card("image", "Container image", "Run an image from a registry.")
//!     .selected("git");
//! assert!(source.render().into_string().contains("<fieldset"));
//! ```
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::choice::Segmented;
//! use maud::Render;
//!
//! let range = Segmented::new(Label("Period"), "range")
//!     .option("1h", "1 h")
//!     .option("24h", "24 h")
//!     .selected("24h")
//!     .hide_label()
//!     .attr("data-on:change", "@get('/stats')");
//! assert!(range.render().into_string().contains("value=\"24h\" checked"));
//! ```

use chadcn::{Attributes, Attrs, Icon, Label, Tag};
use maud::Render;

use super::field::Frame;

/// A checkbox or a switch with its label beside it. Attributes go on the `<input>`.
#[derive(Debug, Clone)]
struct Toggle<'a> {
    frame: Frame<'a>,
    value: Option<&'a str>,
    checked: bool,
    attrs: Attrs,
}

impl<'a> Toggle<'a> {
    fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            value: None,
            checked: false,
            attrs: Attrs::default(),
        }
    }

    fn render(&self, out: &mut String, ui: &'static str) {
        let frame = &self.frame;
        let switch = ui == "switch";
        Tag::open(out, "div")
            .attr("data-ui", ui)
            .finish(&["cn-field"], &Attrs::default());
        out.push_str(if switch {
            "<div class=\"cn-toggle cn-toggle-end\">"
        } else {
            "<div class=\"cn-toggle\">"
        });
        Tag::open(out, "input")
            .attr("id", frame.id())
            .attr("name", frame.name)
            .attr("type", "checkbox")
            .maybe("role", switch.then_some("switch"))
            .maybe("value", self.value)
            .maybe("aria-describedby", frame.described_by())
            .maybe("aria-invalid", frame.invalid())
            .flag("checked", self.checked)
            .flag("required", frame.required)
            .flag("disabled", frame.disabled)
            .finish(
                &[if switch { "cn-switch" } else { "cn-checkbox" }],
                &self.attrs,
            );
        out.push_str("<div class=\"cn-toggle-text\">");
        Tag::open(out, "label")
            .attr("for", frame.id())
            .finish(&["cn-label"], &Attrs::default());
        frame.label.0.render_to(out);
        out.push_str("</label>");
        frame.messages(out);
        out.push_str("</div></div></div>");
    }
}

/// The setters `Checkbox` and `Switch` share.
macro_rules! toggle_setters {
    () => {
        /// Whether it starts on.
        pub fn checked(mut self, checked: bool) -> Self {
            self.0.checked = checked;
            self
        }

        /// What is submitted when on; the browser sends `on` without it.
        pub fn value(mut self, value: &'a str) -> Self {
            self.0.value = Some(value);
            self
        }

        /// The id, when the name is not unique on the page.
        pub fn id(mut self, id: &'a str) -> Self {
            self.0.frame.id = Some(id);
            self
        }

        /// Muted text under the label. Takes text, or inline markup such as a link.
        pub fn help(mut self, help: impl Render) -> Self {
            self.0.frame.help = Some(help.render());
            self
        }

        /// The error the server found; `None` when fine.
        pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
            self.0.frame.error = error.into();
            self
        }

        /// The form cannot be sent unless it is on.
        pub fn required(mut self) -> Self {
            self.0.frame.required = true;
            self
        }

        /// Cannot be changed and is not sent.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.0.frame.disabled = disabled;
            self
        }
    };
}

/// A yes or no that is saved with the form.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Checkbox<'a>(Toggle<'a>);

impl<'a> Checkbox<'a> {
    /// Off, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self(Toggle::new(label, name))
    }

    toggle_setters!();
}

impl Attributes for Checkbox<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.0.attrs
    }
}

impl Render for Checkbox<'_> {
    fn render_to(&self, out: &mut String) {
        self.0.render(out, "checkbox");
    }
}

/// A setting that applies at once.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Switch<'a>(Toggle<'a>);

impl<'a> Switch<'a> {
    /// Off, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self(Toggle::new(label, name))
    }

    toggle_setters!();
}

impl Attributes for Switch<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.0.attrs
    }
}

impl Render for Switch<'_> {
    fn render_to(&self, out: &mut String) {
        self.0.render(out, "switch");
    }
}

#[derive(Debug, Clone, Copy)]
struct Segment<'a> {
    value: &'a str,
    icon: Option<Icon>,
    text: &'a str,
}

/// A few short options in one outlined row, one of them always on: the first
/// without `selected`. Attributes go on every radio input, so `data-bind` works.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Segmented<'a> {
    frame: Frame<'a>,
    segments: Vec<Segment<'a>>,
    selected: Option<&'a str>,
    hide_label: bool,
    small: bool,
    attrs: Attrs,
}

impl<'a> Segmented<'a> {
    /// A control without options yet, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            segments: Vec::new(),
            selected: None,
            hide_label: false,
            small: false,
            attrs: Attrs::default(),
        }
    }

    /// Adds an option that submits `value` and reads `text`.
    pub fn option(mut self, value: &'a str, text: &'a str) -> Self {
        self.segments.push(Segment {
            value,
            icon: None,
            text,
        });
        self
    }

    /// Adds an option with an icon before its text.
    pub fn icon_option(mut self, value: &'a str, icon: Icon, text: &'a str) -> Self {
        self.segments.push(Segment {
            value,
            icon: Some(icon),
            text,
        });
        self
    }

    /// The value that is picked at first.
    pub fn selected(mut self, value: &'a str) -> Self {
        self.selected = Some(value);
        self
    }

    /// The label is read but not shown, when what is around says what is chosen.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Lower options, for a toolbar.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Muted text under the control. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }

    /// The error the server found; `None` when fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }
}

impl Attributes for Segmented<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Segmented<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        Tag::open(out, "fieldset")
            .attr("data-ui", "segmented")
            .maybe("aria-describedby", frame.described_by())
            .flag("disabled", frame.disabled)
            .finish(&["cn-field", "cn-fieldset"], &Attrs::default());
        out.push_str(if self.hide_label {
            "<legend class=\"cn-sr\">"
        } else {
            "<legend class=\"cn-label\">"
        });
        frame.label.0.render_to(out);
        out.push_str("</legend>");
        out.push_str(if self.small {
            "<div class=\"cn-segments cn-segments-sm\">"
        } else {
            "<div class=\"cn-segments\">"
        });
        let picked = self
            .segments
            .iter()
            .position(|s| Some(s.value) == self.selected)
            .unwrap_or(0);
        for (at, segment) in self.segments.iter().enumerate() {
            out.push_str("<label class=\"cn-segment\">");
            Tag::open(out, "input")
                .attr("type", "radio")
                .attr("name", frame.name)
                .attr("value", segment.value)
                .maybe("aria-invalid", frame.invalid())
                .flag("checked", at == picked)
                .finish(&["cn-segment-input"], &self.attrs);
            if let Some(icon) = segment.icon {
                icon.render_to(out);
            }
            segment.text.render_to(out);
            out.push_str("</label>");
        }
        out.push_str("</div>");
        frame.messages(out);
        out.push_str("</fieldset>");
    }
}

#[derive(Debug, Clone, Copy)]
struct Card<'a> {
    value: &'a str,
    title: &'a str,
    description: &'a str,
}

/// One of a few options, each drawn as a card. Attributes go on every radio input, so
/// `data-bind` works.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct RadioCards<'a> {
    frame: Frame<'a>,
    cards: Vec<Card<'a>>,
    selected: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> RadioCards<'a> {
    /// A group without cards yet, submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            cards: Vec::new(),
            selected: None,
            attrs: Attrs::default(),
        }
    }

    /// Adds an option.
    pub fn card(mut self, value: &'a str, title: &'a str, description: &'a str) -> Self {
        self.cards.push(Card {
            value,
            title,
            description,
        });
        self
    }

    /// The value that is picked at first.
    pub fn selected(mut self, value: &'a str) -> Self {
        self.selected = Some(value);
        self
    }

    /// Muted text under the cards. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }

    /// The error the server found; `None` when fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// One card must be picked.
    pub fn required(mut self) -> Self {
        self.frame.required = true;
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }
}

impl Attributes for RadioCards<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for RadioCards<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        Tag::open(out, "fieldset")
            .attr("data-ui", "radio-cards")
            .maybe("aria-describedby", frame.described_by())
            .flag("disabled", frame.disabled)
            .finish(&["cn-field", "cn-fieldset"], &Attrs::default());
        out.push_str("<legend class=\"cn-label\">");
        frame.label.0.render_to(out);
        out.push_str("</legend><div class=\"cn-cards\">");
        for card in &self.cards {
            out.push_str("<label class=\"cn-radio-card\">");
            Tag::open(out, "input")
                .attr("type", "radio")
                .attr("name", frame.name)
                .attr("value", card.value)
                .maybe("aria-invalid", frame.invalid())
                .flag("checked", self.selected == Some(card.value))
                .flag("required", frame.required)
                .finish(&["cn-radio"], &self.attrs);
            out.push_str("<span class=\"cn-radio-title\">");
            card.title.render_to(out);
            out.push_str("</span><span class=\"cn-radio-text\">");
            card.description.render_to(out);
            out.push_str("</span></label>");
        }
        out.push_str("</div>");
        frame.messages(out);
        out.push_str("</fieldset>");
    }
}
