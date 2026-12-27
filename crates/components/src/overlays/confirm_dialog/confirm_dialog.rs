//! A dialog that asks before something that is hard to undo, such as a deletion.
//!
//! ## Use when
//! - Something is deleted, revoked or reset and cannot be taken back. Say in the
//!   consequence what is lost.
//! - The name must be typed first, when a slip would be costly, as in the danger zone of a
//!   server or a database.
//!
//! ## Use instead
//! - A dialog with a form or content of its own: use [`Dialog`](super::dialog::Dialog).
//! - Something that can be undone: do it, and offer Undo in a [`Toast`](super::toast::Toast).
//!
//! ## Accessibility
//! - Named by its title and described by the consequence.
//! - Focus starts on Cancel, so Enter does no harm; Escape and a click outside cancel.
//! - With a typed confirmation the action is disabled until the name matches, and its
//!   field's label says which name.
//! - A server error is an alert inside the dialog, which stays open.
//!
//! ## Examples
//! ```
//! use chadcn::{Attributes, Id, Label};
//! use chadcn_components::button::{Button, Variant};
//! use chadcn_components::confirm_dialog::ConfirmDialog;
//! use maud::{Render, html};
//!
//! const DELETE: Id<'static> = Id::new("delete-app");
//! let page = html! {
//!     (Button::new("Delete").variant(Variant::Danger).opens(DELETE))
//!     (ConfirmDialog::new(DELETE, "Delete this app?", "Its domains and volumes are removed.",
//!         Label("Delete app"))
//!         .name("api").type_to_confirm().action("/apps/api/delete"))
//! };
//! assert!(page.into_string().contains("autofocus"));
//! ```
//! ```
//! use chadcn::{Attributes, Id, Label, js_string};
//! use chadcn_components::button::Button;
//! use chadcn_components::confirm_dialog::ConfirmDialog;
//! use maud::{Render, html};
//!
//! // One dialog for every row: each row sets the signals before it opens.
//! const DELETE: Id<'static> = Id::new("delete-volume");
//! let open = format!("$volume = 7; $volume_name = {}", js_string("data"));
//! let page = html! {
//!     (Button::new("Delete").opens(DELETE).attr("data-on:click", &open))
//!     (ConfirmDialog::new(DELETE, "Delete this volume?", "Its files are lost.",
//!         Label("Delete volume"))
//!         .name_signal("volume_name")
//!         .attr("data-on:submit", "@delete('/volumes/' + $volume)"))
//! };
//! assert!(page.into_string().contains("data-text=\"$volume_name\""));
//! ```
//!
//! ## The request
//! Attributes go on the dialog's `<form>`, so `data-on:submit` sends the request. The action
//! is busy while it runs. The server answers by patching a signal: `_cnOk: true` closes the
//! dialog; `_cnError: "..."` shows the message in it. Check the typed name on the server too:
//! it is submitted as `confirm` with [`ConfirmDialog::action`].

use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, PreEscaped, Render, html};

use super::button::{Button, Variant};
use super::dialog::Dialog;
use super::icon;

/// Where the name of what is deleted comes from.
#[derive(Debug, Clone, Copy)]
enum Name<'a> {
    None,
    Text(&'a str),
    Signal(&'a str),
}

/// A question with a safe answer and a destructive one. Attributes go on the `<form>`.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct ConfirmDialog<'a> {
    id: Id<'a>,
    title: &'a str,
    consequence: &'a str,
    confirm: Label<'a>,
    name: Name<'a>,
    typed: bool,
    action: Option<&'a str>,
    fields: Markup,
    error: Option<&'a str>,
    attrs: Attrs,
}

impl<'a> ConfirmDialog<'a> {
    /// A dialog that [`Button::opens`] opens by the same `id`. `consequence` says what
    /// happens; `confirm` is the label of the destructive button.
    pub fn new(id: Id<'a>, title: &'a str, consequence: &'a str, confirm: Label<'a>) -> Self {
        Self {
            id,
            title,
            consequence,
            confirm,
            name: Name::None,
            typed: false,
            action: None,
            fields: Markup::default(),
            error: None,
            attrs: Attrs::default(),
        }
    }

    /// The name of the thing, shown in the dialog.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Name::Text(name);
        self
    }

    /// Takes the name from a Datastar signal, without the `$`, set when the dialog opens.
    ///
    /// # Panics
    /// If the name holds something else than letters, digits, `_` and `.`.
    pub fn name_signal(mut self, signal: &'a str) -> Self {
        assert!(
            !signal.is_empty()
                && signal
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.'),
            "ConfirmDialog takes a signal name: {signal:?}"
        );
        self.name = Name::Signal(signal);
        self
    }

    /// The action is disabled until the name is typed. Needs [`name`](Self::name) or
    /// [`name_signal`](Self::name_signal).
    pub fn type_to_confirm(mut self) -> Self {
        self.typed = true;
        self
    }

    /// The address the form posts to without a script of its own.
    pub fn action(mut self, url: &'a str) -> Self {
        self.action = Some(url);
        self
    }

    /// Hidden inputs the form sends, such as a token.
    pub fn fields(mut self, fields: Markup) -> Self {
        self.fields = fields;
        self
    }

    /// The error the server found, when it renders the page itself.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.error = error.into();
        self
    }

    fn named(&self) -> Markup {
        match self.name {
            Name::None => Markup::default(),
            Name::Text(name) => html! { strong class="cn-confirm-name" { (name) } },
            Name::Signal(signal) => {
                html! { strong class="cn-confirm-name" data-text={ "$" (signal) } {} }
            }
        }
    }

    fn form(&self, form_id: &str) -> Markup {
        let mut out = String::new();
        Tag::open(&mut out, "form")
            .attr("id", form_id)
            .attr("method", "post")
            .maybe("action", self.action)
            .finish(&["cn-confirm"], &self.attrs);
        let input_id = format!("{}-typed", self.id);
        html! {
            (self.fields)
            @if self.typed {
                div class="cn-field" {
                    label class="cn-label" for=(input_id) { "Type " (self.named()) " to confirm" }
                    input class="cn-input cn-confirm-typed" id=(input_id) name="confirm" type="text"
                        autocomplete="off" autocapitalize="off" spellcheck="false" required;
                }
            } @else if !matches!(self.name, Name::None) {
                p class="cn-confirm-line" { (self.named()) }
            }
            p class="cn-error" role="alert" hidden[self.error.is_none()] {
                (icon::CIRCLE_ALERT) span { (self.error.unwrap_or_default()) }
            }
        }
        .render_to(&mut out);
        out.push_str("</form>");
        PreEscaped(out)
    }
}

impl Attributes for ConfirmDialog<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for ConfirmDialog<'_> {
    /// # Panics
    /// With a typed confirmation and no name to type.
    fn render_to(&self, out: &mut String) {
        assert!(
            !self.typed || !matches!(self.name, Name::None),
            "ConfirmDialog `{}` asks for a typed name: give it `name` or `name_signal`",
            self.id
        );
        let form_id = format!("{}-form", self.id);
        Dialog::new(self.id, self.title)
            .description(self.consequence)
            .unguarded()
            .body(self.form(&form_id))
            .footer(html! {
                (Button::new("Cancel").closes(self.id).flag("autofocus"))
                (Button::new(self.confirm.0).variant(Variant::DangerSolid).submit()
                    .attr("form", &form_id))
            })
            .render_to(out);
    }
}
