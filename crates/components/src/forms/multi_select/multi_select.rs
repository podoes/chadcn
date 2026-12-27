//! Pick several options from a long list: search, tick, and see each choice as a removable
//! tag.
//!
//! ## Use when
//! - Several options are picked from a list: labels, regions, the people to notify.
//!
//! ## Use instead
//! - One option from a long list: use [`Combobox`](super::combobox::Combobox).
//! - One option in a native dropdown: use [`SelectField`](super::field::SelectField).
//! - A few options that fit in view: use [`Checkbox`](super::choice::Checkbox) for each.
//!
//! ## Accessibility
//! - The ARIA combobox pattern with a listbox of several choices: focus stays in the input,
//!   the arrow keys move, Enter ticks or unticks and the list stays open, Escape closes.
//! - Backspace in the empty input removes the last choice. What was added or removed is
//!   announced.
//! - A native `<select multiple>` is underneath: it carries the values into forms and
//!   signals, and without script it is what is shown.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::multi_select::MultiSelect;
//! use maud::Render;
//!
//! let regions = MultiSelect::new(Label("Regions"), "regions")
//!     .group("Europe")
//!     .detailed("fsn", "Falkenstein", "Germany")
//!     .option("hki", "Helsinki")
//!     .selected("fsn")
//!     .flag("data-bind:regions");
//! assert!(regions.render().into_string().contains("<select id=\"regions\" name=\"regions\" multiple"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::multi_select::MultiSelect;
//! use maud::Render;
//!
//! let notify = ["ada", "grace"].into_iter().fold(
//!     MultiSelect::new(Label("Notify"), "notify").placeholder("Add people"),
//!     |field, name| field.option(name, name).selected(name),
//! );
//! assert_eq!(notify.render().into_string().matches(" selected>").count(), 2);
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;
use super::icon;

#[derive(Debug, Clone, Copy)]
enum Entry<'a> {
    Group(&'a str),
    Option {
        value: &'a str,
        text: &'a str,
        detail: Option<&'a str>,
    },
}

/// A labelled select for several options. Attributes go on the `<select>`, which has the
/// field's id and values.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct MultiSelect<'a> {
    frame: Frame<'a>,
    entries: Vec<Entry<'a>>,
    selected: Vec<&'a str>,
    placeholder: &'a str,
    attrs: Attrs,
}

impl<'a> MultiSelect<'a> {
    /// A field without options yet. Each choice is submitted as `name`.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            entries: Vec::new(),
            selected: Vec::new(),
            placeholder: "Choose…",
            attrs: Attrs::default(),
        }
    }

    /// Starts a group: the options added after it belong to it.
    pub fn group(mut self, label: &'a str) -> Self {
        self.entries.push(Entry::Group(label));
        self
    }

    /// Adds an option that submits `value` and reads `text`.
    pub fn option(mut self, value: &'a str, text: &'a str) -> Self {
        self.entries.push(Entry::Option {
            value,
            text,
            detail: None,
        });
        self
    }

    /// Adds an option with a second, muted line.
    pub fn detailed(mut self, value: &'a str, text: &'a str, detail: &'a str) -> Self {
        self.entries.push(Entry::Option {
            value,
            text,
            detail: Some(detail),
        });
        self
    }

    /// Picks the option with this value at first; call it for each.
    pub fn selected(mut self, value: &'a str) -> Self {
        self.selected.push(value);
        self
    }

    /// What the input says while nothing is picked.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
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

    /// The form cannot be sent without it.
    pub fn required(mut self) -> Self {
        self.frame.required = true;
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    fn options(&self, out: &mut String) {
        let mut grouped = false;
        for entry in &self.entries {
            match *entry {
                Entry::Group(label) => {
                    if grouped {
                        out.push_str("</optgroup>");
                    }
                    grouped = true;
                    Tag::open(out, "optgroup")
                        .attr("label", label)
                        .finish(&[], &Attrs::default());
                }
                Entry::Option {
                    value,
                    text,
                    detail,
                } => {
                    Tag::open(out, "option")
                        .attr("value", value)
                        .maybe("data-cn-detail", detail)
                        .flag("selected", self.selected.contains(&value))
                        .finish(&[], &Attrs::default());
                    text.render_to(out);
                    out.push_str("</option>");
                }
            }
        }
        if grouped {
            out.push_str("</optgroup>");
        }
    }
}

impl Attributes for MultiSelect<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for MultiSelect<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let id = frame.id();
        frame.render(out, "multi-select", |out| {
            Tag::open(out, "select")
                .attr("id", id)
                .attr("name", frame.name)
                .flag("multiple", true)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input", "cn-multi-native"], &self.attrs);
            self.options(out);
            out.push_str("</select><div class=\"cn-multi-box\" role=\"group\" hidden>");
            Tag::open(out, "ul")
                .attr("aria-label", format_args!("{}, chosen", frame.label.0))
                .finish(&["cn-multi-tags"], &Attrs::default());
            out.push_str("</ul>");
            Tag::open(out, "input")
                .attr("id", format_args!("{id}-input"))
                .attr("type", "text")
                .attr("role", "combobox")
                .attr("aria-autocomplete", "list")
                .attr("aria-expanded", "false")
                .attr("aria-controls", format_args!("{id}-list"))
                .attr("autocomplete", "off")
                .attr("spellcheck", "false")
                .attr("placeholder", self.placeholder)
                .finish(&["cn-multi-input"], &Attrs::default());
            icon::CHEVRON_DOWN.render_to(out);
            out.push_str("<template>");
            icon::X.render_to(out);
            out.push_str("</template></div><div popover=\"manual\" class=\"cn-multi-popup\">");
            Tag::open(out, "div")
                .attr("id", format_args!("{id}-list"))
                .attr("role", "listbox")
                .attr("aria-multiselectable", "true")
                .attr("aria-label", frame.label.0)
                .finish(&[], &Attrs::default());
            out.push_str(
                "</div><div class=\"cn-multi-empty\" hidden>No matches</div></div>\
                 <span class=\"cn-sr\" role=\"status\"></span>",
            );
        });
    }
}
