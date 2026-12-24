use std::fmt::{Display, Write as _};

use maud::Escaper;

/// Extra attributes a caller puts on a component's element: Datastar's `data-on:click`
/// and `data-bind:*`, `aria-*`, `data-*`, more classes.
///
/// Names are `&'static str`, so data from a request can never become an attribute name.
/// Values are escaped as they are added. The whole list lives in one buffer, and an empty
/// list allocates nothing.
///
/// HTML escaping does not protect a value the browser runs as code: quote data inside a
/// `data-on:*` expression with [`js_string`](crate::js_string) first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attrs {
    class: String,
    rest: String,
}

impl Attrs {
    /// Adds `name="value"`. The name `class` adds to the element's classes instead.
    ///
    /// # Panics
    /// If `name` is empty or holds a character that would end an attribute name.
    pub fn set(&mut self, name: &'static str, value: impl Display) {
        if name == "class" {
            self.add_class(value);
            return;
        }
        assert_name(name);
        self.rest.push(' ');
        self.rest.push_str(name);
        self.rest.push_str("=\"");
        escape_into(&mut self.rest, value);
        self.rest.push('"');
    }

    /// Adds an attribute without a value, such as `required` or `data-indicator:saving`.
    ///
    /// # Panics
    /// If `name` is empty or holds a character that would end an attribute name.
    pub fn set_flag(&mut self, name: &'static str) {
        assert_name(name);
        self.rest.push(' ');
        self.rest.push_str(name);
    }

    /// Adds classes after the component's own.
    pub fn add_class(&mut self, class: impl Display) {
        if !self.class.is_empty() {
            self.class.push(' ');
        }
        escape_into(&mut self.class, class);
    }

    /// The classes, already escaped.
    pub(crate) fn class_list(&self) -> &str {
        &self.class
    }

    /// The other attributes, already escaped, each with a leading space.
    pub(crate) fn rest(&self) -> &str {
        &self.rest
    }
}

pub(crate) fn escape_into(out: &mut String, value: impl Display) {
    // Writing into a String cannot fail; only a broken `Display` impl returns an error.
    write!(Escaper::new(out), "{value}").expect("a Display implementation returned an error");
}

pub(crate) fn assert_name(name: &str) {
    let ok = !name.is_empty()
        && !name
            .bytes()
            .any(|b| b.is_ascii_control() || b" \"'<>/=&".contains(&b));
    assert!(ok, "not an attribute name: {name:?}");
}

/// The attribute methods every component builder has.
///
/// ```
/// # use chadcn::{Attributes, Attrs};
/// # #[derive(Default)] struct Button { attrs: Attrs }
/// # impl Attributes for Button { fn attrs_mut(&mut self) -> &mut Attrs { &mut self.attrs } }
/// let button = Button::default()
///     .attr("data-on:click", "$open = true")
///     .flag("data-indicator:saving")
///     .class("wide");
/// # let _ = button.attrs;
/// ```
pub trait Attributes: Sized {
    /// The component's attribute list.
    fn attrs_mut(&mut self) -> &mut Attrs;

    /// Adds `name="value"`, escaped. See [`Attrs::set`].
    ///
    /// # Panics
    /// If `name` is not a valid attribute name.
    #[must_use]
    fn attr(mut self, name: &'static str, value: impl Display) -> Self {
        self.attrs_mut().set(name, value);
        self
    }

    /// Adds an attribute without a value. See [`Attrs::set_flag`].
    ///
    /// # Panics
    /// If `name` is not a valid attribute name.
    #[must_use]
    fn flag(mut self, name: &'static str) -> Self {
        self.attrs_mut().set_flag(name);
        self
    }

    /// Adds classes after the component's own.
    #[must_use]
    fn class(mut self, class: impl Display) -> Self {
        self.attrs_mut().add_class(class);
        self
    }
}

impl Attributes for Attrs {
    fn attrs_mut(&mut self) -> &mut Attrs {
        self
    }
}
