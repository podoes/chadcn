//! Stroke icons drawn inline, named by constants so a typo does not compile.
//!
//! ## Use when
//! - An icon supports a word, or is the face of an [`IconButton`](super::button::IconButton).
//!
//! ## Use instead
//! - A status: use [`Badge`](super::badge::Badge), which adds a word and a shape.
//!
//! ## Accessibility
//! - Icons are hidden from assistive technology; the control around them carries the name.
//! - Never use an icon alone to say something.
//!
//! ## Examples
//! ```
//! use chadcn_components::icon;
//! use maud::Render;
//! assert!(icon::CHECK.render().into_string().contains("aria-hidden=\"true\""));
//! ```
//!
//! Add your own icon as a 24x24 stroke path:
//! ```
//! use chadcn_components::icon::Icon;
//! const DOT: Icon = Icon::new(r#"<circle cx="12" cy="12" r="4" />"#);
//! # let _ = DOT;
//! ```
//!
//! The paths below are from Lucide (ISC License, Copyright (c) Lucide Icons and
//! Contributors; some derived from Feather, MIT License, Copyright (c) Cole Bemis).

use maud::Render;

/// The drawing of one icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon(&'static str);

impl Icon {
    /// An icon from SVG elements on a 24x24 grid. They are written to the page unescaped,
    /// which is why they must be `'static`: never build one from data.
    #[must_use]
    pub const fn new(elements: &'static str) -> Self {
        Self(elements)
    }
}

impl Render for Icon {
    fn render_to(&self, out: &mut String) {
        out.push_str(
            "<svg data-ui=\"icon\" class=\"cn-icon\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" \
             focusable=\"false\">",
        );
        out.push_str(self.0);
        out.push_str("</svg>");
    }
}

/// A tick.
pub const CHECK: Icon = Icon::new(r#"<path d="M20 6 9 17l-5-5"/>"#);
/// A chevron pointing down.
pub const CHEVRON_DOWN: Icon = Icon::new(r#"<path d="m6 9 6 6 6-6"/>"#);
/// An exclamation mark in a circle.
pub const CIRCLE_ALERT: Icon = Icon::new(
    r#"<circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>"#,
);
/// A tick in a circle.
pub const CIRCLE_CHECK: Icon =
    Icon::new(r#"<circle cx="12" cy="12" r="10"/><path d="m16 9-5.5 5.5L8 12"/>"#);
/// Two stacked sheets.
pub const COPY: Icon = Icon::new(
    r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
);
/// Three dots in a row.
pub const ELLIPSIS: Icon = Icon::new(
    r#"<circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/>"#,
);
/// An open eye.
pub const EYE: Icon = Icon::new(
    r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/>"#,
);
/// A crossed out eye.
pub const EYE_OFF: Icon = Icon::new(
    r#"<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/>"#,
);
/// An inbox tray.
pub const INBOX: Icon = Icon::new(
    r#"<polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/>"#,
);
/// An "i" in a circle.
pub const INFO: Icon =
    Icon::new(r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#);
/// A plus sign.
pub const PLUS: Icon = Icon::new(r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#);
/// A magnifying glass.
pub const SEARCH: Icon =
    Icon::new(r#"<path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/>"#);
/// A trash can.
pub const TRASH: Icon = Icon::new(
    r#"<path d="M10 11v6"/><path d="M14 11v6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M3 6h18"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#,
);
/// An exclamation mark in a triangle.
pub const TRIANGLE_ALERT: Icon = Icon::new(
    r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#,
);
/// A cross.
pub const X: Icon = Icon::new(r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#);
