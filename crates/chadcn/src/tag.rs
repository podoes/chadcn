use std::fmt::Display;

use crate::Attrs;
use crate::attrs::{assert_name, escape_into};

/// Writes one opening tag into a buffer, then the caller's [`Attrs`].
///
/// maud cannot splice a list of attributes into an element, so a component that forwards
/// them writes its opening tag with this and its content with maud. Nothing here
/// allocates beyond the output buffer. The component writes the closing tag.
#[derive(Debug)]
#[must_use = "call `finish`, or the tag stays open"]
pub struct Tag<'a> {
    out: &'a mut String,
    start: usize,
}

impl<'a> Tag<'a> {
    /// Starts `<name`.
    ///
    /// # Panics
    /// If `name` is not a valid name.
    pub fn open(out: &'a mut String, name: &'static str) -> Self {
        assert_name(name);
        let start = out.len();
        out.push('<');
        out.push_str(name);
        Self { out, start }
    }

    /// Adds `name="value"`, escaped.
    ///
    /// # Panics
    /// If `name` is not a valid attribute name.
    pub fn attr(self, name: &'static str, value: impl Display) -> Self {
        assert_name(name);
        self.out.push(' ');
        self.out.push_str(name);
        self.out.push_str("=\"");
        escape_into(self.out, value);
        self.out.push('"');
        self
    }

    /// Adds the attribute when there is a value.
    ///
    /// # Panics
    /// If `name` is not a valid attribute name.
    pub fn maybe(self, name: &'static str, value: Option<impl Display>) -> Self {
        match value {
            Some(value) => self.attr(name, value),
            None => self,
        }
    }

    /// Adds a valueless attribute when `on`.
    ///
    /// # Panics
    /// If `name` is not a valid attribute name.
    pub fn flag(self, name: &'static str, on: bool) -> Self {
        if on {
            assert_name(name);
            self.out.push(' ');
            self.out.push_str(name);
        }
        self
    }

    /// Writes `class` (the component's classes, then the caller's), the caller's other
    /// attributes and `>`.
    ///
    /// # Panics
    /// In debug builds, if the caller adds an attribute the component already wrote: the
    /// browser would silently ignore the second one.
    pub fn finish(self, classes: &[&str], extra: &Attrs) {
        let mut separator = " class=\"";
        for class in classes.iter().copied().filter(|c| !c.is_empty()) {
            self.out.push_str(separator);
            escape_into(self.out, class);
            separator = " ";
        }
        if !extra.class_list().is_empty() {
            self.out.push_str(separator);
            self.out.push_str(extra.class_list());
            separator = " ";
        }
        if separator == " " {
            self.out.push('"');
        }
        if cfg!(debug_assertions) {
            let own = &self.out[self.start..];
            for name in names(extra.rest()) {
                assert!(
                    !names(own).any(|n| n == name),
                    "the component already sets `{name}`; use its method instead of attr()"
                );
            }
        }
        self.out.push_str(extra.rest());
        self.out.push('>');
    }
}

/// The attribute names in escaped markup such as ` a="x" b c="y"`.
fn names(markup: &str) -> impl Iterator<Item = &str> {
    // Values are escaped, so every `"` opens or closes one: even pieces are between values.
    markup
        .split('"')
        .step_by(2)
        .flat_map(|piece| piece.split_ascii_whitespace())
        .filter(|word| !word.starts_with('<'))
        .map(|word| word.trim_end_matches('='))
}
