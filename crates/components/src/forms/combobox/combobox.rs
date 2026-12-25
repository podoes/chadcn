//! A select with a search box, for long lists: option groups, a second line per option, and
//! options that the server searches.
//!
//! ## Use when
//! - Picking a region, registry, repository or time zone from a long dropdown, one of many.
//!   From about eight options a search box helps.
//!
//! ## Use instead
//! - A short list: use the native select, [`SelectField`](super::field::SelectField).
//! - Two to five options in view: use [`RadioCards`](super::choice::RadioCards) or
//!   [`Segmented`](super::choice::Segmented).
//! - Searching the page or running a command: use
//!   [`CommandMenu`](super::command_menu::CommandMenu) or
//!   [`SearchField`](super::search_field::SearchField).
//!
//! ## Accessibility
//! - The ARIA combobox pattern with a listbox: focus stays in the input, the arrow keys
//!   move, Enter picks, Escape closes and keeps the value.
//! - A native `<select>` is underneath: it carries the value into forms and signals, and
//!   without script it is what is shown.
//! - An option's second line is part of its name.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::combobox::Combobox;
//! use maud::Render;
//!
//! let region = Combobox::new(Label("Region"), "region")
//!     .placeholder("Choose a region")
//!     .group("Europe")
//!     .detailed("fra", "Frankfurt", "Germany")
//!     .group("America")
//!     .option("ash", "Ashburn")
//!     .flag("data-bind:region");
//! assert!(region.render().into_string().contains("<optgroup label=\"Europe\">"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::combobox::{Combobox, ComboboxOptions};
//! use maud::Render;
//!
//! // The server searches. It answers with the inside of `#repo`.
//! let repo = Combobox::new(Label("Repository"), "repo")
//!     .search("@get('/repos?q=' + encodeURIComponent(el.value))");
//! let reply = ComboboxOptions::new().option("7", "acme/api");
//! assert!(repo.render().into_string().contains("data-on:input__debounce"));
//! assert_eq!(reply.render().into_string(), "<option value=\"7\">acme/api</option>");
//! ```
//!
//! ## Options from the server
//! With [`Combobox::search`] the list shows what the server sends, unfiltered. Answer the
//! request by patching the inner HTML of the select, `#` and the field's id, with
//! [`ComboboxOptions`]. The picked option stays picked when a reply leaves it out.

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

use super::field::Frame;
use super::icon;

#[derive(Debug, Clone, Copy)]
enum Item<'a> {
    Group(&'a str),
    Option {
        value: &'a str,
        text: &'a str,
        detail: Option<&'a str>,
    },
}

/// The setters `Combobox` and `ComboboxOptions` share, on `options`.
macro_rules! option_setters {
    () => {
        /// Starts a group: the options added after it belong to it.
        pub fn group(mut self, label: &'a str) -> Self {
            self.options.0.push(Item::Group(label));
            self
        }

        /// Adds an option that submits `value` and reads `text`.
        pub fn option(mut self, value: &'a str, text: &'a str) -> Self {
            self.options.0.push(Item::Option {
                value,
                text,
                detail: None,
            });
            self
        }

        /// Adds an option with a second, muted line.
        pub fn detailed(mut self, value: &'a str, text: &'a str, detail: &'a str) -> Self {
            self.options.0.push(Item::Option {
                value,
                text,
                detail: Some(detail),
            });
            self
        }
    };
}

/// The items and which one is picked.
#[derive(Debug, Clone, Default)]
struct List<'a>(Vec<Item<'a>>, Option<&'a str>);

impl List<'_> {
    fn render(&self, out: &mut String) {
        let mut grouped = false;
        for item in &self.0 {
            match *item {
                Item::Group(label) => {
                    if grouped {
                        out.push_str("</optgroup>");
                    }
                    grouped = true;
                    Tag::open(out, "optgroup")
                        .attr("label", label)
                        .finish(&[], &Attrs::default());
                }
                Item::Option {
                    value,
                    text,
                    detail,
                } => {
                    Tag::open(out, "option")
                        .attr("value", value)
                        .maybe("data-cn-detail", detail)
                        .flag("selected", self.1 == Some(value))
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

/// The options alone, as a server sends them to a [`Combobox::search`].
#[derive(Debug, Clone, Default)]
#[must_use = "a component does nothing until it is rendered"]
pub struct ComboboxOptions<'a> {
    options: List<'a>,
}

impl<'a> ComboboxOptions<'a> {
    /// No options yet; none at all reads as "no matches".
    pub fn new() -> Self {
        Self::default()
    }

    /// The value that is picked.
    pub fn selected(mut self, value: &'a str) -> Self {
        self.options.1 = Some(value);
        self
    }

    option_setters!();
}

impl Render for ComboboxOptions<'_> {
    fn render_to(&self, out: &mut String) {
        self.options.render(out);
    }
}

/// A labelled select with a search box. Attributes go on the `<select>`, which has the
/// field's id and value.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Combobox<'a> {
    frame: Frame<'a>,
    options: List<'a>,
    placeholder: &'a str,
    search: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> Combobox<'a> {
    /// A combobox without options yet.
    pub fn new(label: Label<'a>, name: &'a str) -> Self {
        Self {
            frame: Frame::new(label, name),
            options: List::default(),
            placeholder: "Choose…",
            search: None,
            attrs: Attrs::default(),
        }
    }

    /// The value that is picked at first.
    pub fn selected(mut self, value: &'a str) -> Self {
        self.options.1 = Some(value);
        self
    }

    /// What the empty input says; also the empty option of the select.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// A Datastar expression that asks the server for matching options as someone types;
    /// `el.value` is what was typed.
    pub fn search(mut self, expression: &'a str) -> Self {
        self.search = Some(expression);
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

    /// The form cannot be sent without a value.
    pub fn required(mut self) -> Self {
        self.frame.required = true;
        self
    }

    /// Cannot be changed and is not sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    option_setters!();
}

impl Attributes for Combobox<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Combobox<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        let id = frame.id();
        frame.render(out, "combobox", |out| {
            out.push_str("<div class=\"cn-select cn-combobox-native\">");
            Tag::open(out, "select")
                .attr("id", id)
                .attr("name", frame.name)
                .maybe("aria-describedby", frame.described_by())
                .maybe("aria-invalid", frame.invalid())
                .flag("required", frame.required)
                .flag("disabled", frame.disabled)
                .finish(&["cn-input"], &self.attrs);
            Tag::open(out, "option")
                .attr("value", "")
                .flag("selected", self.options.1.is_none_or(str::is_empty))
                .finish(&[], &Attrs::default());
            self.placeholder.render_to(out);
            out.push_str("</option>");
            self.options.render(out);
            out.push_str("</select>");
            icon::CHEVRON_DOWN.render_to(out);
            out.push_str("</div><div class=\"cn-combobox-box\" hidden>");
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
                .maybe("data-on:input__debounce.200ms", self.search)
                .finish(&["cn-input", "cn-combobox-input"], &Attrs::default());
            icon::CHEVRON_DOWN.render_to(out);
            out.push_str("</div>");
            Tag::open(out, "div")
                .attr("popover", "manual")
                .flag("data-cn-remote", self.search.is_some())
                .finish(&["cn-combobox-popup"], &Attrs::default());
            Tag::open(out, "div")
                .attr("id", format_args!("{id}-list"))
                .attr("role", "listbox")
                .attr("aria-label", frame.label.0)
                .finish(&["cn-combobox-list"], &Attrs::default());
            out.push_str("</div><div class=\"cn-combobox-empty\" role=\"status\"></div></div>");
        });
    }
}
