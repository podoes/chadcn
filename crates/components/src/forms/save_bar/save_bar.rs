//! The bar a settings form is saved from. It appears only while the form differs from what
//! was loaded, with Discard and Save.
//!
//! ## Use when
//! - A settings form on a page is edited and then saved or discarded as a whole, so that
//!   unsaved changes are never lost: leaving the page first warns.
//!
//! ## Use instead
//! - A form in a dialog, or one that creates something: use a
//!   [`Button`](super::button::Button) that submits it.
//! - A setting that applies at once: use [`Switch`](super::choice::Switch).
//!
//! ## Accessibility
//! - "Unsaved changes" is announced when the bar appears; a server error is an alert.
//! - Save is the form's submit button, so Enter in a field saves.
//! - Leaving the page with unsaved changes asks first.
//! - Without script the bar is always shown: Save submits the form and Discard resets it.
//!
//! ## Examples
//! ```
//! use chadcn::Attributes;
//! use chadcn_components::save_bar::SaveBar;
//! use maud::{Render, html};
//!
//! let page = html! {
//!     form "data-on:submit"="@post('/settings')" {
//!         input "data-bind:name";
//!         (SaveBar::new(&["name"]))
//!     }
//! };
//! assert!(page.into_string().contains("Unsaved changes"));
//! ```
//! ```
//! use chadcn_components::save_bar::SaveBar;
//! use maud::Render;
//!
//! // What a server without script renders after it refused the values.
//! let bar = SaveBar::new(&["host"]).error("The host could not be reached.");
//! assert!(bar.render().into_string().contains("role=\"alert\""));
//! ```
//!
//! ## The form
//! Put the bar last inside the `<form>`, after the fields its signals are bound to. Each
//! form is a scope of its own: the bar keeps its snapshot on its own element, so the bars
//! of two forms cannot share one. Signals are page wide, so give the fields of two forms
//! different names.
//!
//! The server answers the form's request by patching a signal: `_cnOk: true` makes what was
//! sent the new baseline and the bar goes away; `_cnError: "..."` shows the message. A
//! reply that redirects needs `_cnOk` before the redirect.

use chadcn::{Attributes, Attrs, Tag};
use maud::Render;

use super::icon;

/// The bar of one form. Attributes go on the bar.
#[derive(Debug, Clone)]
#[must_use = "a component does nothing until it is rendered"]
pub struct SaveBar<'a> {
    signals: &'a [&'a str],
    error: Option<&'a str>,
    save: &'a str,
    busy_signal: Option<&'a str>,
    error_signal: Option<&'a str>,
    attrs: Attrs,
}

fn assert_signals(signals: &[&str]) {
    let named = |name: &&str| {
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
    };
    assert!(
        !signals.is_empty() && signals.iter().all(named),
        "SaveBar watches signal names: {signals:?}"
    );
}

impl<'a> SaveBar<'a> {
    /// Watches the Datastar `signals` the form's fields are bound to, without the `$`.
    ///
    /// # Panics
    /// If there is no signal, or a name holds something else than letters, digits, `_` and
    /// `.`: the names become script.
    pub fn new(signals: &'a [&'a str]) -> Self {
        assert_signals(signals);
        Self {
            signals,
            error: None,
            save: "Save changes",
            busy_signal: None,
            error_signal: None,
            attrs: Attrs::default(),
        }
    }

    /// The error the server found, when it renders the page itself.
    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.error = error.into();
        self
    }

    /// The label of the save button, "Save changes" otherwise.
    pub fn save_label(mut self, label: &'a str) -> Self {
        self.save = label;
        self
    }

    /// A Datastar signal, without the `$`, that is true while the form's request runs, for
    /// whatever else on the page waits for it.
    ///
    /// # Panics
    /// If the name is not a signal name.
    pub fn busy_signal(mut self, signal: &'a str) -> Self {
        assert_signals(&[signal]);
        self.busy_signal = Some(signal);
        self
    }

    /// A Datastar signal, without the `$`, that the server puts a refusal in. It is shown in
    /// the bar and emptied by Discard.
    ///
    /// # Panics
    /// If the name is not a signal name.
    pub fn error_signal(mut self, signal: &'a str) -> Self {
        assert_signals(&[signal]);
        self.error_signal = Some(signal);
        self
    }
}

impl Attributes for SaveBar<'_> {
    fn attrs_mut(&mut self) -> &mut Attrs {
        &mut self.attrs
    }
}

impl Render for SaveBar<'_> {
    fn render_to(&self, out: &mut String) {
        let mut values = String::from("[");
        for (at, signal) in self.signals.iter().enumerate() {
            values.push_str(if at == 0 { "$" } else { ", $" });
            values.push_str(signal);
        }
        values.push(']');
        Tag::open(out, "div")
            .attr("data-ui", "save-bar")
            .attr(
                "data-effect",
                format_args!(
                    "el.cnNow = JSON.stringify({values}); \
                     el.dispatchEvent(new Event('chadcn:values', {{ bubbles: true }}))"
                ),
            )
            .finish(&["cn-save-bar"], &self.attrs);
        out.push_str(
            "<span class=\"cn-sr\" role=\"status\"></span><div class=\"cn-save-panel\">\
             <div class=\"cn-save-text\"><strong>Unsaved changes</strong> \
             <span class=\"cn-save-count\"></span>",
        );
        let line = Tag::open(out, "p").attr("role", "alert");
        match self.error_signal {
            // Datastar shows and fills it; the script leaves it alone.
            Some(signal) => line
                .attr("data-show", format_args!("${signal}"))
                .attr("style", "display: none")
                .finish(&["cn-error"], &Attrs::default()),
            None => line
                .flag("data-cn-said", true)
                .flag("hidden", self.error.is_none())
                .finish(&["cn-error"], &Attrs::default()),
        }
        icon::CIRCLE_ALERT.render_to(out);
        match self.error_signal {
            Some(signal) => Tag::open(out, "span")
                .attr("data-text", format_args!("${signal}"))
                .finish(&[], &Attrs::default()),
            None => out.push_str("<span>"),
        }
        if let Some(error) = self.error {
            error.render_to(out);
        }
        out.push_str("</span></p></div><div class=\"cn-save-actions\">");
        let clear = self
            .error_signal
            .map(|signal| format!("; ${signal} = ''"))
            .unwrap_or_default();
        Tag::open(out, "button")
            .attr("type", "reset")
            .attr(
                "data-on:click",
                format_args!(
                    "el.closest('form').dispatchEvent(new Event('chadcn:discard')); \
                     evt.preventDefault(); \
                     {values} = JSON.parse(el.closest('.cn-save-bar').cnSaved){clear}"
                ),
            )
            .finish(&["cn-button", "cn-button-ghost"], &Attrs::default());
        out.push_str("Discard</button>");
        let save = Tag::open(out, "button").attr("type", "submit");
        match self.busy_signal {
            Some(signal) => save
                .attr("data-indicator", signal)
                .attr("data-attr:disabled", format_args!("${signal}"))
                .finish(&["cn-button", "cn-button-primary"], &Attrs::default()),
            None => save.finish(&["cn-button", "cn-button-primary"], &Attrs::default()),
        }
        out.push_str("<span>");
        self.save.render_to(out);
        out.push_str("</span></button></div></div></div>");
    }
}
