use maud::Render;

/// The drawing of one icon. The constants are in the `icon` component.
///
/// It lives here because other components take it as an argument: the app can copy and
/// change any component and they still agree on this type.
///
/// ```
/// const DOT: chadcn::Icon = chadcn::Icon::new(r#"<circle cx="12" cy="12" r="4" />"#);
/// # let _ = DOT;
/// ```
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
