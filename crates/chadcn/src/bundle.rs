use crate::fingerprint;

/// The stylesheet and script of one component; either may be empty.
#[derive(Debug, Clone, Copy)]
#[allow(
    clippy::exhaustive_structs,
    reason = "written as a literal by the generated module list of an app"
)]
pub struct Part {
    /// The component.
    pub name: &'static str,
    /// Its stylesheet.
    pub css: &'static str,
    /// Its script.
    pub js: &'static str,
}

/// What an app serves: one stylesheet and one script.
///
/// ```
/// use chadcn::{Bundle, Part};
///
/// let part = |name, css| Part { name, css, js: "" };
/// let library = [part("base", "a{}"), part("button", "b{}")];
/// let bundle = Bundle::new(":root{}", &library, &[part("button", "mine{}")]);
/// assert_eq!(bundle.css, ":root{}a{}mine{}");
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Bundle {
    /// The theme, then every component's stylesheet.
    pub css: String,
    /// Every script. Load it with `defer`.
    pub js: String,
    /// Changes when either does: put it in their URLs.
    pub version: u64,
}

impl Bundle {
    /// Joins `theme` and the `library`'s parts. A part in `own` takes the place of the
    /// library's part of the same name, so an ejected component is served once.
    #[must_use]
    pub fn new(theme: &str, library: &[Part], own: &[Part]) -> Self {
        let mut css = theme.to_owned();
        let mut js = String::new();
        let replaced = library
            .iter()
            .map(|part| own.iter().find(|o| o.name == part.name).unwrap_or(part));
        let added = own
            .iter()
            .filter(|o| !library.iter().any(|part| part.name == o.name));
        for part in replaced.chain(added) {
            css.push_str(part.css);
            js.push_str(part.js);
        }
        let version = fingerprint(&css) ^ fingerprint(&js);
        Self { css, js, version }
    }
}
