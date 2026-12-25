//! A round button or mark with one or two initials, for an account.
//!
//! ## Use when
//! - Standing for a person or a team: the account button in a top bar, a member in a list.
//!
//! ## Use instead
//! - A button that does something else: use [`IconButton`](super::button::IconButton).
//!
//! ## Accessibility
//! - It cannot be built without a [`Label`]: initials alone name nobody.
//! - By default it is a real button; give it `popovertarget` or a `data-on:click`.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Label};
//! use chadcn_components::avatar::Avatar;
//! use maud::Render;
//!
//! let account = Avatar::new(Label("Account"), "C").attr("popovertarget", "account");
//! assert!(account.render().into_string().contains("aria-label=\"Account\""));
//! ```
//! ```
//! use chadcn::Label;
//! use chadcn_components::avatar::Avatar;
//! use maud::Render;
//!
//! let member = Avatar::new(Label("Platform team"), "PT").still();
//! assert!(member.render().into_string().contains("role=\"img\""));
//! ```

use chadcn::{Attributes, Attrs, Label, Tag};
use maud::Render;

/// Initials in a circle. Attributes go on it.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct Avatar<'a> {
    label: Label<'a>,
    initials: &'a str,
    still: bool,
    picture: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> Avatar<'a> {
    /// A button showing the first two characters of `initials`.
    pub fn new(label: Label<'a>, initials: &'a str) -> Self {
        Self {
            label,
            initials,
            still: false,
            picture: None,
            attrs: Attrs::default(),
        }
    }

    /// A picture of the account that cannot be pressed.
    pub fn still(mut self) -> Self {
        self.still = true;
        self
    }

    /// A picture over the initials, which show while it loads or when it cannot.
    pub fn picture(mut self, src: &'a str) -> Self {
        self.picture = Some(src);
        self
    }
}

impl Attributes for Avatar<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for Avatar<'_> {
    fn render_to(&self, out: &mut String) {
        let element = if self.still { "span" } else { "button" };
        Tag::open(out, element)
            .attr("data-ui", "avatar")
            .maybe("type", (!self.still).then_some("button"))
            .maybe("role", self.still.then_some("img"))
            .attr("aria-label", self.label.0)
            .finish(&["cn-avatar"], &self.attrs);
        let end = self
            .initials
            .char_indices()
            .nth(2)
            .map_or(self.initials.len(), |(at, _)| at);
        self.initials[..end].render_to(out);
        if let Some(src) = self.picture {
            Tag::open(out, "img")
                .attr("src", src)
                .attr("alt", "")
                .attr("width", 64)
                .attr("height", 64)
                .attr("decoding", "async")
                .finish(&["cn-avatar-pic"], &Attrs::default());
        }
        out.push_str("</");
        out.push_str(element);
        out.push('>');
    }
}
