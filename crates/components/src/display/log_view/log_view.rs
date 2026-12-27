//! A log pane that stays at the newest line while the server appends to it.
//!
//! ## Use when
//! - Showing logs or other output that arrives line by line: a deploy, a build, a
//!   running app.
//! - Someone has to search a log for one line, or see only its errors.
//!
//! ## Use instead
//! - A fixed text such as a config file: use [`CodeBlock`](super::code_block::CodeBlock).
//! - Events with several columns to compare: use [`Table`](super::table::Table).
//!
//! ## Accessibility
//! - A `log` region named by its [`Label`], which the keyboard can focus and scroll; new
//!   lines are announced politely.
//! - The level is written on every line; colour only repeats it.
//! - It follows the end until the reader scrolls up, and again once they scroll back down.
//! - The tools are ordinary controls: a tick box, a button, radio buttons and a search box.
//!   Whether the log is live is written, and said when it ends.
//!
//! ## Examples
//! ```
//! use chadcn::{Id, Label};
//! use chadcn_components::log_view::{Level, LogLine, LogView};
//! use maud::Render;
//!
//! let logs = LogView::new(Id::new("deploy-logs"), Label("Deploy log"))
//!     .line(LogLine::new("listening on 0.0.0.0:8080").time("14:06:01"))
//!     .line(LogLine::new("connection refused on 5432").level(Level::Error).source("postgres"));
//! assert!(logs.render().into_string().contains("role=\"log\""));
//! ```
//!
//! To add lines later, render each [`LogLine`] alone and append it to the element with the
//! view's id, for example with a Datastar patch in `append` mode on `#deploy-logs`:
//! ```
//! use chadcn_components::log_view::LogLine;
//! use maud::Render;
//!
//! let next = LogLine::new("valkey is back").time("14:06:13").render().into_string();
//! assert!(next.starts_with("<div class=\"cn-log-line\">"));
//! ```
//!
//! With [`tools`](LogView::tools) the reader can stop following, copy, keep only a level and
//! search. The log says "Live" until the pane has the attribute `data-cn-ended`; a signal can
//! set it:
//! ```
//! use chadcn::{Attributes, Id, Label};
//! use chadcn_components::log_view::LogView;
//! use maud::Render;
//!
//! let build = LogView::new(Id::new("build"), Label("Build log"))
//!     .title("Build log #148")
//!     .tools()
//!     .attr("data-attr:data-cn-ended", "$ended");
//! assert!(build.render().into_string().contains("Search the log"));
//! ```

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render};

use super::button::{Button, Size};
use super::choice::Segmented;
use super::icon;
use super::search_field::SearchField;

/// How serious a line is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Level {
    /// Detail that matters only when looking for a fault.
    Debug,
    /// Something happened.
    #[default]
    Info,
    /// The start of the next part of the work.
    Step,
    /// Something went well.
    Success,
    /// Something is wrong but it goes on.
    Warn,
    /// Something failed.
    Error,
    /// The line does not say.
    Unknown,
}

/// One line. Render it alone to append it to a [`LogView`] that is on the page.
#[derive(Debug, Clone, Copy)]
#[must_use = "a line does nothing until it is rendered"]
pub struct LogLine<'a> {
    message: &'a str,
    time: Option<&'a str>,
    source: Option<&'a str>,
    level: Level,
}

impl<'a> LogLine<'a> {
    /// An info line without time or source.
    pub fn new(message: &'a str) -> Self {
        Self {
            message,
            time: None,
            source: None,
            level: Level::default(),
        }
    }

    /// When it happened, already formatted.
    pub fn time(mut self, time: &'a str) -> Self {
        self.time = Some(time);
        self
    }

    /// Who said it: a service or a container.
    pub fn source(mut self, source: &'a str) -> Self {
        self.source = Some(source);
        self
    }

    /// How serious it is.
    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }
}

impl Render for LogLine<'_> {
    fn render_to(&self, out: &mut String) {
        let (open, level) = match self.level {
            Level::Unknown => ("<div class=\"cn-log-line\">", "unknown"),
            Level::Debug => ("<div class=\"cn-log-line cn-log-debug\">", "debug"),
            Level::Info => ("<div class=\"cn-log-line\">", "info"),
            Level::Step => ("<div class=\"cn-log-line cn-log-step\">", "step"),
            Level::Success => ("<div class=\"cn-log-line cn-log-success\">", "ok"),
            Level::Warn => ("<div class=\"cn-log-line cn-log-warn\">", "warn"),
            Level::Error => ("<div class=\"cn-log-line cn-log-error\">", "error"),
        };
        out.push_str(open);
        if let Some(time) = self.time {
            out.push_str("<span class=\"cn-log-time\">");
            time.render_to(out);
            out.push_str("</span> ");
        }
        out.push_str("<span class=\"cn-log-level\">");
        out.push_str(level);
        out.push_str("</span> ");
        if let Some(source) = self.source {
            out.push_str("<span class=\"cn-log-source\">");
            source.render_to(out);
            out.push_str("</span> ");
        }
        out.push_str("<span class=\"cn-log-message\">");
        self.message.render_to(out);
        out.push_str("</span></div>");
    }
}

/// The pane. Attributes go on it; its id is where new lines are appended.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct LogView<'a> {
    id: Id<'a>,
    label: Label<'a>,
    lines: Vec<LogLine<'a>>,
    title: Option<Markup>,
    tools: bool,
    attrs: Attrs,
}

impl<'a> LogView<'a> {
    /// A pane without lines. `id` must be unique on the page.
    pub fn new(id: Id<'a>, label: Label<'a>) -> Self {
        Self {
            id,
            label,
            lines: Vec::new(),
            title: None,
            tools: false,
            attrs: Attrs::default(),
        }
    }

    /// Adds a line.
    pub fn line(mut self, line: LogLine<'a>) -> Self {
        self.lines.push(line);
        self
    }

    /// Adds many lines.
    pub fn lines(mut self, lines: impl IntoIterator<Item = LogLine<'a>>) -> Self {
        self.lines.extend(lines);
        self
    }

    /// A heading over the lines. Takes text, or inline markup such as a number in it.
    pub fn title(mut self, title: impl Render) -> Self {
        self.title = Some(title.render());
        self
    }

    /// Adds whether it is live, Follow, Copy, the levels and a search over the lines.
    pub fn tools(mut self) -> Self {
        self.tools = true;
        self
    }

    fn bar(&self, out: &mut String) {
        out.push_str("<div class=\"cn-log-bar\"><div class=\"cn-log-row\">");
        if let Some(title) = &self.title {
            out.push_str("<h2 class=\"cn-log-title\">");
            title.render_to(out);
            out.push_str("</h2>");
        }
        if !self.tools {
            out.push_str("</div></div>");
            return;
        }
        // `form=""` keeps the tools out of a form around the log: they are never sent.
        out.push_str(
            "<span class=\"cn-log-live\" role=\"status\">Live</span>\
             <label class=\"cn-log-follow cn-log-tool\"><input type=\"checkbox\" class=\"cn-checkbox\" \
             form=\"\" autocomplete=\"off\" data-cn-log-follow checked>Follow</label>\
             <div class=\"cn-log-tool\">",
        );
        Button::new("Copy")
            .size(Size::Small)
            .icon(icon::COPY)
            .attr("data-cn-log-copy", "")
            .render_to(out);
        out.push_str("</div></div><div class=\"cn-log-row cn-log-tool\">");
        let level = format!("{}-level", self.id);
        Segmented::new(Label("Lines to show"), &level)
            .hide_label()
            .small()
            .option("all", "All")
            .option("info", "Info")
            .option("warn", "Warn")
            .option("error", "Error")
            .attr("form", "")
            .attr("autocomplete", "off")
            .render_to(out);
        let search = format!("{}-search", self.id);
        SearchField::new(Label("Search the log"), &search)
            .placeholder("Search the log")
            .attr("form", "")
            .attr("autocomplete", "off")
            .render_to(out);
        out.push_str("</div></div>");
    }
}

impl Attributes for LogView<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for LogView<'_> {
    fn render_to(&self, out: &mut String) {
        let panel = self.tools || self.title.is_some();
        if panel {
            out.push_str("<div class=\"cn-log-panel\">");
            self.bar(out);
        }
        Tag::open(out, "div")
            .attr("data-ui", "log-view")
            .attr("id", self.id)
            .attr("role", "log")
            .attr("aria-label", self.label.0)
            .attr("tabindex", "0")
            .finish(&["cn-log"], &self.attrs);
        // Nothing but lines inside, so that an empty pane matches `:empty`.
        for line in &self.lines {
            line.render_to(out);
        }
        out.push_str("</div>");
        if self.tools {
            out.push_str(
                "<p class=\"cn-log-none\" role=\"status\" hidden>\
                 No lines match. Change the level or the search.</p>",
            );
        }
        if panel {
            out.push_str("</div>");
        }
    }
}
