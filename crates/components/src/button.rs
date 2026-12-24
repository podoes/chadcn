//! Buttons, icon buttons and links that look like buttons.
//!
//! ## Use when
//! - Something happens when it is pressed. Pick the variant by what the action means:
//!   one `Primary` per view, `Danger` for destructive actions, `DangerSolid` only for the
//!   last button that confirms a deletion.
//!
//! ## Use instead
//! - Going to another page inside a sentence: use a plain `<a>`.
//! - A setting that applies at once: use [`Switch`](super::choice::Switch).
//! - Several actions on one object: use [`Menu`](super::menu::Menu).
//!
//! ## Accessibility
//! - A button is a `<button>`, a link is an `<a href>`; neither is faked with the other.
//! - An icon button cannot be built without a [`Label`](chadcn::Label), its accessible name.
//! - A loading button is disabled and `aria-busy`.
//!
//! ## Examples
//! ```
//! use chadcn::Attributes;
//! use chadcn_components::button::{Button, Variant};
//! use maud::Render;
//!
//! let deploy = Button::new("Deploy")
//!     .variant(Variant::Primary)
//!     .attr("data-on:click", "@post('/deploy')");
//! assert!(deploy.render().into_string().contains("data-on:click="));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::{button::IconButton, icon};
//! use maud::Render;
//!
//! let delete = IconButton::new(Label("Delete app"), icon::TRASH);
//! assert!(delete.render().into_string().contains("aria-label=\"Delete app\""));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::Render;

use super::icon::Icon;

/// What the action means.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    /// The default outline, for everything that is not special.
    #[default]
    Secondary,
    /// The main action of a view.
    Primary,
    /// A low priority action, without an outline.
    Ghost,
    /// A destructive action.
    Danger,
    /// The button that confirms a deletion.
    DangerSolid,
}

impl Variant {
    const fn class(self) -> &'static str {
        match self {
            Self::Secondary => "cn-button-secondary",
            Self::Primary => "cn-button-primary",
            Self::Ghost => "cn-button-ghost",
            Self::Danger => "cn-button-danger",
            Self::DangerSolid => "cn-button-danger-solid",
        }
    }
}

/// How tall the button is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Size {
    /// 34px.
    Small,
    /// 40px.
    #[default]
    Medium,
    /// 44px.
    Large,
}

impl Size {
    const fn class(self) -> &'static str {
        match self {
            Self::Small => "cn-button-sm",
            Self::Medium => "",
            Self::Large => "cn-button-lg",
        }
    }
}

/// What a press does to another element, through HTML invoker commands.
#[derive(Debug, Clone, Copy)]
struct Command<'a> {
    name: &'static str,
    target: Id<'a>,
}

/// A button with a text label, or a link drawn as one.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Button<'a> {
    label: &'a str,
    href: Option<&'a str>,
    variant: Variant,
    size: Size,
    icon: Option<Icon>,
    command: Option<Command<'a>>,
    submit: bool,
    disabled: bool,
    loading: bool,
    attrs: Attrs,
}

impl<'a> Button<'a> {
    /// A `<button type="button">`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            href: None,
            variant: Variant::default(),
            size: Size::default(),
            icon: None,
            command: None,
            submit: false,
            disabled: false,
            loading: false,
            attrs: Attrs::default(),
        }
    }

    /// An `<a href>` drawn as a button, for navigation.
    pub fn link(label: &'a str, href: &'a str) -> Self {
        Self {
            href: Some(href),
            ..Self::new(label)
        }
    }

    /// What the action means.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// How tall the button is.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Submits the form around it.
    pub fn submit(mut self) -> Self {
        self.submit = true;
        self
    }

    /// Cannot be pressed. A disabled link loses its `href`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Work is running: shows a spinner and cannot be pressed.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Opens the [`Dialog`](super::dialog::Dialog) with this id as a modal.
    pub fn opens(mut self, dialog: Id<'a>) -> Self {
        self.command = Some(Command {
            name: "show-modal",
            target: dialog,
        });
        self
    }

    /// Closes the dialog with this id without submitting anything.
    pub fn closes(mut self, dialog: Id<'a>) -> Self {
        self.command = Some(Command {
            name: "close",
            target: dialog,
        });
        self
    }
}

impl Attributes for Button<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Button<'_> {
    fn render_to(&self, out: &mut String) {
        let off = self.disabled || self.loading;
        let classes = ["cn-button", self.variant.class(), self.size.class()];
        let busy = self.loading.then_some("true");
        let element = if let Some(href) = self.href {
            Tag::open(out, "a")
                .attr("data-ui", "button")
                .maybe("href", (!off).then_some(href))
                .maybe("aria-disabled", off.then_some("true"))
                .maybe("aria-busy", busy)
                .finish(&classes, &self.attrs);
            "</a>"
        } else {
            let command = self.command;
            Tag::open(out, "button")
                .attr("data-ui", "button")
                .attr("type", if self.submit { "submit" } else { "button" })
                .maybe("command", command.map(|c| c.name))
                .maybe("commandfor", command.map(|c| c.target))
                .maybe(
                    "aria-haspopup",
                    command.filter(|c| c.name == "show-modal").map(|_| "dialog"),
                )
                .maybe("aria-busy", busy)
                .flag("disabled", off)
                .finish(&classes, &self.attrs);
            "</button>"
        };
        if let Some(icon) = self.icon {
            icon.render_to(out);
        }
        out.push_str("<span>");
        self.label.render_to(out);
        out.push_str("</span>");
        out.push_str(element);
    }
}

/// A square button that shows only an icon.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct IconButton<'a> {
    label: Label<'a>,
    icon: Icon,
    variant: Variant,
    size: Size,
    command: Option<Command<'a>>,
    disabled: bool,
    attrs: Attrs,
}

impl<'a> IconButton<'a> {
    /// `label` is the accessible name; an icon says nothing to a screen reader.
    pub fn new(label: Label<'a>, icon: Icon) -> Self {
        Self {
            label,
            icon,
            variant: Variant::default(),
            size: Size::default(),
            command: None,
            disabled: false,
            attrs: Attrs::default(),
        }
    }

    /// What the action means.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// How large the button is.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Cannot be pressed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Opens the dialog with this id as a modal.
    pub fn opens(mut self, dialog: Id<'a>) -> Self {
        self.command = Some(Command {
            name: "show-modal",
            target: dialog,
        });
        self
    }

    /// Closes the dialog with this id.
    pub fn closes(mut self, dialog: Id<'a>) -> Self {
        self.command = Some(Command {
            name: "close",
            target: dialog,
        });
        self
    }
}

impl Attributes for IconButton<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for IconButton<'_> {
    fn render_to(&self, out: &mut String) {
        let command = self.command;
        Tag::open(out, "button")
            .attr("data-ui", "icon-button")
            .attr("type", "button")
            .attr("aria-label", self.label.0)
            .maybe("command", command.map(|c| c.name))
            .maybe("commandfor", command.map(|c| c.target))
            .flag("disabled", self.disabled)
            .finish(
                &[
                    "cn-button",
                    "cn-button-square",
                    self.variant.class(),
                    self.size.class(),
                ],
                &self.attrs,
            );
        self.icon.render_to(out);
        out.push_str("</button>");
    }
}
