//! Many checkboxes under one name, in sections, with a tick for all of them and a count.
//!
//! ## Use when
//! - Any number of a fixed set of options is on, and all of them should be in sight: which
//!   events to send, which days to run.
//!
//! ## Use instead
//! - More options than a person reads through: use
//!   [`MultiSelect`](super::multi_select::MultiSelect).
//! - What a role may do with each thing: use
//!   [`PermissionGrid`](super::permission_grid::PermissionGrid).
//! - A single yes or no: use [`Checkbox`](super::choice::Checkbox).
//!
//! ## Accessibility
//! - It cannot be built without a [`Label`]: it is the `<legend>`.
//! - Each option is a [`Checkbox`](super::choice::Checkbox), so it has its own name and Space
//!   ticks it.
//! - The ticks for a section and for all are mixed while some options are on. They are not
//!   sent, and are not shown without script.
//!
//! ## Examples
//! ```
//! use chadcn::Label;
//! use chadcn_components::{checkbox_group::CheckboxGroup, choice::Checkbox};
//! use maud::Render;
//!
//! let events = CheckboxGroup::new(Label("Events"), "events")
//!     .section("Deploys")
//!     .option(Checkbox::new(Label("Deploy failed"), "events").id("ev-failed").value("failed").checked(true))
//!     .option(Checkbox::new(Label("Deploy succeeded"), "events").id("ev-ok").value("ok"))
//!     .section("Servers")
//!     .option(Checkbox::new(Label("Server down"), "events").id("ev-down").value("down"));
//! assert!(events.render().into_string().contains("Select all"));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::{checkbox_group::CheckboxGroup, choice::Checkbox};
//! use maud::Render;
//!
//! let days = CheckboxGroup::new(Label("Run on"), "days")
//!     .option(Checkbox::new(Label("Monday"), "days").id("mon").value("mon"))
//!     .option(Checkbox::new(Label("Tuesday"), "days").id("tue").value("tue"))
//!     .error("Pick at least one day.");
//! assert!(days.render().into_string().contains("role=\"alert\""));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::{Markup, Render};

use super::field::Frame;

#[derive(Debug, Clone)]
struct Section<'a> {
    title: Option<&'a str>,
    options: Vec<Markup>,
}

/// Checkboxes under one legend. Attributes go on the `<fieldset>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct CheckboxGroup<'a> {
    frame: Frame<'a>,
    sections: Vec<Section<'a>>,
    attrs: Attrs,
}

impl<'a> CheckboxGroup<'a> {
    /// A group without options yet. `id` names it for its messages; each option brings its
    /// own name and id.
    pub fn new(label: Label<'a>, id: &'a str) -> Self {
        Self {
            frame: Frame::new(label, id),
            sections: Vec::new(),
            attrs: Attrs::default(),
        }
    }

    /// Starts a section: the options added after it belong to it.
    pub fn section(mut self, title: &'a str) -> Self {
        self.sections.push(Section {
            title: Some(title),
            options: Vec::new(),
        });
        self
    }

    /// Adds an option: a [`Checkbox`](super::choice::Checkbox).
    pub fn option(mut self, option: impl Render) -> Self {
        let option = option.render();
        match self.sections.last_mut() {
            Some(section) => section.options.push(option),
            None => self.sections.push(Section {
                title: None,
                options: vec![option],
            }),
        }
        self
    }

    /// Muted text under the options. Takes text, or inline markup such as a link.
    pub fn help(mut self, help: impl Render) -> Self {
        self.frame.help = Some(help.render());
        self
    }

    /// The error the server found; `None` when fine.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.frame.error = error.into();
        self
    }

    /// None can be changed and none is sent.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }
}

impl Attributes for CheckboxGroup<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

/// A tick for several others, and what it says.
fn all(out: &mut String, name: &str, text: &str) {
    out.push_str("<label class=\"cn-checks-all\">");
    Tag::open(out, "input")
        .attr("type", "checkbox")
        .attr("aria-label", name)
        .attr("autocomplete", "off")
        .flag("data-cn-all", true)
        .finish(&["cn-checkbox"], &Attrs::default());
    out.push_str("<span>");
    text.render_to(out);
    out.push_str("</span></label>");
}

impl Render for CheckboxGroup<'_> {
    fn render_to(&self, out: &mut String) {
        let frame = &self.frame;
        Tag::open(out, "fieldset")
            .attr("id", frame.id())
            .attr("data-ui", "checkbox-group")
            .maybe("aria-describedby", frame.described_by())
            .flag("disabled", frame.disabled)
            .finish(&["cn-field", "cn-fieldset"], &self.attrs);
        out.push_str("<legend class=\"cn-label\">");
        frame.label.0.render_to(out);
        out.push_str(if frame.error.is_some() {
            "</legend><div class=\"cn-checks cn-checks-invalid\">"
        } else {
            "</legend><div class=\"cn-checks\">"
        });
        let count: usize = self.sections.iter().map(|s| s.options.len()).sum();
        if count > 1 {
            out.push_str("<div class=\"cn-checks-top\">");
            let name = format!("Select all: {}", frame.label.0);
            all(out, &name, "Select all");
            out.push_str("<span class=\"cn-checks-count\"></span></div>");
        }
        for section in &self.sections {
            let Some(title) = section.title else {
                out.push_str("<div class=\"cn-checks-part\">");
                section.options(out);
                out.push_str("</div>");
                continue;
            };
            Tag::open(out, "div")
                .attr("role", "group")
                .attr("aria-label", title)
                .finish(&["cn-checks-part", "cn-checks-titled"], &Attrs::default());
            if section.options.len() > 1 {
                all(out, &format!("{title}: all"), title);
            } else {
                out.push_str("<span class=\"cn-checks-all\">");
                title.render_to(out);
                out.push_str("</span>");
            }
            section.options(out);
            out.push_str("</div>");
        }
        out.push_str("</div>");
        frame.messages(out);
        out.push_str("</fieldset>");
    }
}

impl Section<'_> {
    fn options(&self, out: &mut String) {
        out.push_str("<div class=\"cn-checks-options\">");
        for option in &self.options {
            option.render_to(out);
        }
        out.push_str("</div>");
    }
}
