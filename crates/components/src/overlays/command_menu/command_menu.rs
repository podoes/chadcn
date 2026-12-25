//! The Ctrl K window: a search box over results the server gives, picked by keyboard.
//!
//! ## Use when
//! - Someone wants to jump anywhere or run a command without leaving the keyboard.
//!
//! ## Use instead
//! - Filtering the list on the page: use [`SearchField`](super::search_field::SearchField).
//! - The actions of one object: use [`Menu`](super::menu::Menu).
//! - Picking a value in a form: use [`SelectField`](super::field::SelectField).
//!
//! ## Accessibility
//! - A modal `<dialog>` named by its [`Label`]; Escape closes it and focus returns.
//! - The input is a combobox over a listbox: Up and Down move, Enter picks, and the
//!   picked row is filled and says Enter. The number of results is announced.
//! - Ctrl K or Cmd K opens the first one on the page, and closes it again.
//!
//! ## Giving results
//! The component does not filter. Attributes go on the input, so ask the server from
//! there and patch [`CommandResults`] back; it has the id the window expects. Without
//! script the input is a form field: set `CommandMenu::action` to a results page.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Id, Label};
//! use chadcn_components::command_menu::{CommandItem, CommandMenu, CommandResults};
//! use maud::Render;
//!
//! const SEARCH: Id<'static> = Id::new("search");
//! let results = CommandResults::new(SEARCH)
//!     .group("Resources")
//!     .item(CommandItem::link("api", "/apps/api").detail("Application"));
//! let window = CommandMenu::new(SEARCH, Label("Search apps, logs, settings"))
//!     .results(results)
//!     .attr("data-on:input__debounce.150ms", "@get('/search')");
//! assert!(window.render().into_string().contains("role=\"combobox\""));
//! ```
//! ```
//! use chadcn::Id;
//! use chadcn_components::command_menu::CommandResults;
//! use maud::Render;
//!
//! let none = CommandResults::new(Id::new("search")).empty("Nothing matches");
//! assert!(none.render().into_string().contains("Nothing matches"));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

use super::button::{IconButton, Variant};
use super::empty_state::EmptyState;
use super::icon::{self, Icon};

/// One result. Attributes go on its element.
#[derive(Debug, Clone)]
#[must_use = "a result does nothing until the results hold it"]
pub struct CommandItem<'a> {
    text: &'a str,
    href: Option<&'a str>,
    detail: Option<&'a str>,
    icon: Option<Icon>,
    mark: Option<Markup>,
    attrs: Attrs,
}

impl<'a> CommandItem<'a> {
    /// A place to go.
    pub fn link(text: &'a str, href: &'a str) -> Self {
        Self {
            href: Some(href),
            ..Self::button(text)
        }
    }

    /// Something to do; say what it does with `data-on:click`.
    pub fn button(text: &'a str) -> Self {
        Self {
            text,
            href: None,
            detail: None,
            icon: None,
            mark: None,
            attrs: Attrs::default(),
        }
    }

    /// The app's own drawing in place of an [`Icon`].
    pub fn mark(mut self, mark: Markup) -> Self {
        self.mark = Some(mark);
        self
    }

    /// A second line, such as the kind and where it is.
    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    fn write(&self, out: &mut String, menu: &str, at: usize, typed: &str) {
        let id = format_args!("{menu}-option-{at}");
        let selected = if at == 0 { "true" } else { "false" };
        let classes = ["cn-command-item"];
        let element = if let Some(href) = self.href {
            Tag::open(out, "a")
                .attr("href", href)
                .attr("id", id)
                .attr("role", "option")
                .attr("tabindex", "-1")
                .attr("aria-selected", selected)
                .finish(&classes, &self.attrs);
            "</a>"
        } else {
            Tag::open(out, "button")
                .attr("type", "button")
                .attr("id", id)
                .attr("role", "option")
                .attr("tabindex", "-1")
                .attr("aria-selected", selected)
                .finish(&classes, &self.attrs);
            "</button>"
        };
        if let Some(mark) = &self.mark {
            mark.render_to(out);
        } else if let Some(icon) = self.icon {
            icon.render_to(out);
        }
        out.push_str("<span class=\"cn-command-words\"><span class=\"cn-command-name\">");
        write_matched(out, self.text, typed);
        out.push_str("</span>");
        if let Some(detail) = self.detail {
            out.push_str("<span class=\"cn-command-detail\">");
            detail.render_to(out);
            out.push_str("</span>");
        }
        out.push_str("</span><kbd class=\"cn-command-key cn-command-enter\" aria-hidden=\"true\">Enter</kbd>");
        out.push_str(element);
    }
}

/// `text` with the first part that matches `typed` in bold.
fn write_matched(out: &mut String, text: &str, typed: &str) {
    // ASCII folding keeps every byte where it was, so the range cuts `text` too.
    let at = (!typed.is_empty())
        .then(|| text.to_ascii_lowercase().find(&typed.to_ascii_lowercase()))
        .flatten();
    let Some(at) = at else {
        return text.render_to(out);
    };
    let end = at + typed.len();
    text[..at].render_to(out);
    out.push_str("<b>");
    text[at..end].render_to(out);
    out.push_str("</b>");
    text[end..].render_to(out);
}

#[derive(Debug, Clone)]
enum Entry<'a> {
    Group(&'a str),
    Item(Box<CommandItem<'a>>),
}

/// What the window lists. Attributes go on its root.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct CommandResults<'a> {
    menu: Id<'a>,
    entries: Vec<Entry<'a>>,
    empty: &'a str,
    typed: &'a str,
    attrs: Attrs,
}

impl<'a> CommandResults<'a> {
    /// No results yet, for the window with the id `menu`.
    pub fn new(menu: Id<'a>) -> Self {
        Self {
            menu,
            entries: Vec::new(),
            empty: "No results",
            typed: "",
            attrs: Attrs::default(),
        }
    }

    /// Titles the results that follow.
    pub fn group(mut self, title: &'a str) -> Self {
        self.entries.push(Entry::Group(title));
        self
    }

    /// Adds a result.
    pub fn item(mut self, item: CommandItem<'a>) -> Self {
        self.entries.push(Entry::Item(Box::new(item)));
        self
    }

    /// What was typed: the part of each name that matches it is bold.
    pub fn highlight(mut self, typed: &'a str) -> Self {
        self.typed = typed;
        self
    }

    /// What to say when there is nothing.
    pub fn empty(mut self, text: &'a str) -> Self {
        self.empty = text;
        self
    }
}

impl Attributes for CommandResults<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for CommandResults<'_> {
    fn render_to(&self, out: &mut String) {
        let menu = self.menu.as_str();
        Tag::open(out, "div")
            .attr("data-ui", "command-results")
            .attr("id", format_args!("{menu}-results"))
            .finish(&["cn-command-results"], &self.attrs);
        Tag::open(out, "div")
            .attr("id", format_args!("{menu}-list"))
            .attr("role", "listbox")
            .attr("aria-label", "Results")
            .finish(&["cn-command-list"], &Attrs::default());
        let mut count = 0;
        let mut groups = 0;
        for entry in &self.entries {
            match entry {
                Entry::Group(title) => {
                    if groups > 0 {
                        out.push_str("</div>");
                    }
                    let id = format!("{menu}-group-{groups}");
                    Tag::open(out, "div")
                        .attr("role", "group")
                        .attr("aria-labelledby", &id)
                        .finish(&["cn-command-group"], &Attrs::default());
                    Tag::open(out, "div")
                        .attr("id", &id)
                        .attr("role", "presentation")
                        .finish(&["cn-command-heading"], &Attrs::default());
                    title.render_to(out);
                    out.push_str("</div>");
                    groups += 1;
                }
                Entry::Item(item) => {
                    item.write(out, menu, count, self.typed);
                    count += 1;
                }
            }
        }
        if groups > 0 {
            out.push_str("</div>");
        }
        out.push_str("</div>");
        if count == 0 {
            EmptyState::new(self.empty)
                .icon(icon::SEARCH)
                .render_to(out);
        }
        out.push_str("<span class=\"cn-sr\" role=\"status\">");
        count.render_to(out);
        out.push_str(if count == 1 { " result" } else { " results" });
        out.push_str("</span></div>");
    }
}

/// The button that opens the window, and the window. Attributes go on the input.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct CommandMenu<'a> {
    id: Id<'a>,
    label: Label<'a>,
    action: Option<&'a str>,
    value: Option<&'a str>,
    input_label: Option<&'a str>,
    placeholder: Option<&'a str>,
    close_label: &'a str,
    window_label: Option<&'a str>,
    results: CommandResults<'a>,
    attrs: Attrs,
}

impl<'a> CommandMenu<'a> {
    /// `label` is what the button says and names the window. `id` is unique on the page.
    pub fn new(id: Id<'a>, label: Label<'a>) -> Self {
        Self {
            id,
            label,
            action: None,
            value: None,
            input_label: None,
            placeholder: None,
            close_label: "Close",
            window_label: None,
            results: CommandResults::new(id),
            attrs: Attrs::default(),
        }
    }

    /// What the window lists when it opens.
    ///
    /// # Panics
    /// If the results were made for another window, so patching them would miss.
    pub fn results(mut self, results: CommandResults<'a>) -> Self {
        assert!(
            results.menu.as_str() == self.id.as_str(),
            "command menu `{}`: make its results with CommandResults::new of the same id",
            self.id.as_str()
        );
        self.results = results;
        self
    }

    /// The page that searches without script, sent `q`.
    pub fn action(mut self, href: &'a str) -> Self {
        self.action = Some(href);
        self
    }

    /// The input's accessible name, when it says more than the button.
    pub fn input_label(mut self, label: &'a str) -> Self {
        self.input_label = Some(label);
        self
    }

    /// The input's placeholder, the label otherwise.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// The window's accessible name, the button's label otherwise.
    pub fn window_label(mut self, label: &'a str) -> Self {
        self.window_label = Some(label);
        self
    }

    /// The name of the button that closes the window, "Close" otherwise.
    pub fn close_label(mut self, label: &'a str) -> Self {
        self.close_label = label;
        self
    }

    /// The text the input starts with.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }
}

impl Attributes for CommandMenu<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for CommandMenu<'_> {
    fn render_to(&self, out: &mut String) {
        let id = self.id.as_str();
        out.push_str("<div data-ui=\"command-menu\" class=\"cn-command-root\">");
        Tag::open(out, "button")
            .attr("type", "button")
            .attr("command", "show-modal")
            .attr("commandfor", id)
            .attr("aria-haspopup", "dialog")
            .attr("aria-keyshortcuts", "Control+K Meta+K")
            .finish(&["cn-command-trigger"], &Attrs::default());
        icon::SEARCH.render_to(out);
        out.push_str("<span class=\"cn-command-trigger-text\">");
        self.label.0.render_to(out);
        out.push_str(
            "</span><kbd class=\"cn-command-key\" aria-hidden=\"true\">Ctrl K</kbd></button>",
        );
        Tag::open(out, "dialog")
            .attr("data-ui", "command-window")
            .attr("id", id)
            .attr("closedby", "any")
            .attr("aria-label", self.window_label.unwrap_or(self.label.0))
            .finish(&["cn-command"], &Attrs::default());
        Tag::open(out, "form")
            .attr("role", "search")
            .maybe("action", self.action)
            .finish(&["cn-command-bar"], &Attrs::default());
        icon::SEARCH.render_to(out);
        Tag::open(out, "input")
            .attr("type", "text")
            .attr("name", "q")
            .attr("role", "combobox")
            .attr("aria-label", self.input_label.unwrap_or(self.label.0))
            .attr("aria-expanded", "true")
            .attr("aria-controls", format_args!("{id}-list"))
            .attr("aria-autocomplete", "list")
            .attr("autocomplete", "off")
            .attr("spellcheck", "false")
            .attr("enterkeyhint", "go")
            .maybe("value", self.value)
            .attr("placeholder", self.placeholder.unwrap_or(self.label.0))
            .flag("autofocus", true)
            .finish(&["cn-command-input"], &self.attrs);
        IconButton::new(Label(self.close_label), icon::X)
            .variant(Variant::Ghost)
            .closes(self.id)
            .render_to(out);
        out.push_str("</form>");
        self.results.render_to(out);
        out.push_str(
            "<div class=\"cn-command-help\" aria-hidden=\"true\"><span>↑ ↓ move</span>\
             <span>Enter open</span><span>Esc close</span></div></dialog></div>",
        );
    }
}
