//! The registry: the component sources built into this crate, and what follows from them.

use std::borrow::Cow;
use std::collections::BTreeSet;

use serde::Serialize;

use crate::Error;

/// The sources of one component.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Component {
    /// The name used on the command line, also the module name.
    pub name: &'static str,
    /// The Rust source; empty for `base`.
    pub rust: &'static str,
    /// The stylesheet, if it has one.
    pub css: Option<&'static str>,
    /// The script, if it has one.
    pub js: Option<&'static str>,
}

macro_rules! source {
    ($file:expr) => {
        include_str!(concat!("../../components/src/", $file))
    };
}

macro_rules! component {
    ($name:literal, $css:expr, $js:expr) => {
        Component {
            name: $name,
            rust: source!(concat!($name, ".rs")),
            css: $css,
            js: $js,
        }
    };
    ($name:literal) => {
        component!($name, Some(source!(concat!($name, ".css"))), None)
    };
    ($name:literal, js) => {
        component!(
            $name,
            Some(source!(concat!($name, ".css"))),
            Some(source!(concat!($name, ".js")))
        )
    };
}

/// Shared styles and script every app gets from `init`.
pub const BASE: Component = Component {
    name: "base",
    rust: "",
    css: Some(include_str!("../../components/src/base.css")),
    js: Some(include_str!("../../components/src/base.js")),
};

/// Every component, by name.
pub const COMPONENTS: [Component; 13] = [
    component!("badge"),
    component!("button"),
    component!("card"),
    component!("choice"),
    component!("dialog", js),
    component!("empty_state"),
    component!("field", js),
    component!("icon"),
    component!("menu", js),
    component!("table"),
    component!("tabs", js),
    component!("toast", js),
    component!("tooltip", js),
];

/// The themes `init` can write, by name.
pub const THEMES: [(&str, &str); 2] = [
    (
        "neutral",
        include_str!("../../components/themes/neutral.css"),
    ),
    ("warm", include_str!("../../components/themes/warm.css")),
];

/// The component and type that cover an element written by hand, if one does. `kind` is
/// the `type` of an `input`; `text` says whether there is visible text inside.
#[must_use]
pub fn covering(
    element: &str,
    kind: Option<&str>,
    text: bool,
) -> Option<(&'static str, &'static str)> {
    Some(match element {
        "button" if text => ("button", "Button"),
        "button" => ("button", "IconButton"),
        "input" => match kind {
            Some("hidden" | "file" | "range" | "color" | "image") => return None,
            Some("checkbox") => ("choice", "Checkbox"),
            Some("radio") => ("choice", "RadioCards"),
            Some("password") => ("field", "PasswordField"),
            Some("submit" | "button" | "reset") => ("button", "Button"),
            _ => ("field", "Input"),
        },
        "select" => ("field", "SelectField"),
        "textarea" => ("field", "TextArea"),
        "dialog" => ("dialog", "Dialog"),
        "table" => ("table", "Table"),
        _ => return None,
    })
}

/// How an application names a component's type.
#[must_use]
pub fn path(component: &str, type_name: &str) -> String {
    format!("ui::{component}::{type_name}")
}

/// The component called `name`; `-` and `_` are the same.
///
/// # Errors
/// [`Error::UnknownComponent`].
pub fn component(name: &str) -> Result<&'static Component, Error> {
    let wanted = name.replace('-', "_");
    COMPONENTS
        .iter()
        .find(|c| c.name == wanted)
        .ok_or_else(|| Error::UnknownComponent(name.to_owned()))
}

/// The stylesheet of the theme called `name`.
///
/// # Errors
/// [`Error::UnknownTheme`].
pub fn theme(name: &str) -> Result<&'static str, Error> {
    THEMES
        .iter()
        .find(|(theme, _)| *theme == name)
        .map(|(_, css)| *css)
        .ok_or_else(|| Error::UnknownTheme {
            name: name.to_owned(),
            themes: THEMES.map(|(theme, _)| theme).join(", "),
        })
}

impl Component {
    /// The files an app gets, as `(file name, content)`.
    ///
    /// Rust sources are adapted for the app: their examples name `crate::ui` and are not
    /// run there, where this workspace already runs them.
    #[must_use]
    pub fn files(&self) -> Vec<(String, Cow<'static, str>)> {
        let mut files = Vec::with_capacity(3);
        if !self.rust.is_empty() {
            files.push((
                format!("{}.rs", self.name),
                Cow::Owned(installed(self.rust)),
            ));
        }
        for (ext, content) in [("css", self.css), ("js", self.js)] {
            if let Some(content) = content {
                files.push((format!("{}.{ext}", self.name), Cow::Borrowed(content)));
            }
        }
        files
    }

    /// The components this one needs: the modules it imports and the owners of the
    /// classes it writes.
    #[must_use]
    pub fn dependencies(&self) -> Vec<&'static str> {
        let mut needed = BTreeSet::new();
        for other in &COMPONENTS {
            if other.name == self.name {
                continue;
            }
            let imported = self.rust.lines().any(|line| {
                line.strip_prefix("use super::")
                    .and_then(|rest| rest.strip_prefix(other.name))
                    .is_some_and(|rest| rest.starts_with([':', ';']))
            });
            let styled = other.css.is_some_and(|css| {
                self.classes().any(|class| {
                    defines(css, class) && !self.css.is_some_and(|own| defines(own, class))
                })
            });
            if imported || styled {
                needed.insert(other.name);
            }
        }
        needed.into_iter().collect()
    }

    /// The `cn-*` classes the Rust source writes.
    fn classes(&self) -> impl Iterator<Item = &'static str> {
        self.rust
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .flat_map(|line| line.split(['"', ' ']))
            .filter(|word| word.starts_with("cn-"))
    }

    /// A hash over the files an app gets; it changes when any of them does.
    #[must_use]
    pub fn hash(&self) -> String {
        let mut all = String::new();
        for (name, content) in self.files() {
            all.push_str(&name);
            all.push_str(&content);
        }
        hex(&all)
    }
}

/// The `--cn-*` tokens `css` reads.
pub(crate) fn tokens(css: &str) -> Vec<String> {
    let tokens: BTreeSet<&str> = css
        .split("var(")
        .skip(1)
        .filter_map(|rest| rest.split([')', ',']).next())
        .filter(|token| token.starts_with("--cn-"))
        .collect();
    tokens.into_iter().map(str::to_owned).collect()
}

pub(crate) fn hex(content: &str) -> String {
    format!("{:016x}", chadcn::fingerprint(content))
}

/// Whether a selector in `css` starts with `.class`, which makes the stylesheet its owner:
/// `.cn-toast > .cn-button` adjusts a button and does not own it.
fn defines(css: &str, class: &str) -> bool {
    css.lines().any(|line| {
        line.strip_prefix('.')
            .and_then(|rest| rest.strip_prefix(class))
            .is_some_and(|rest| {
                !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            })
    })
}

fn installed(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut in_example = false;
    for line in source.lines() {
        if line
            .trim_start()
            .strip_prefix("//! ")
            .is_some_and(|doc| doc.starts_with("```"))
        {
            out.push_str(if in_example { line } else { "//! ```ignore" });
            in_example = !in_example;
        } else {
            out.push_str(&line.replace("chadcn_components::", "crate::ui::"));
        }
        out.push('\n');
    }
    out
}

/// One component in the [`manifest`].
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Entry {
    /// The name.
    pub name: &'static str,
    /// The file names.
    pub files: Vec<String>,
    /// Components installed with it.
    pub dependencies: Vec<&'static str>,
    /// Hash of the files.
    pub hash: String,
}

/// The registry manifest: names, files, dependencies and content hashes.
#[must_use]
pub fn manifest() -> Vec<Entry> {
    COMPONENTS
        .iter()
        .map(|c| Entry {
            name: c.name,
            files: c.files().into_iter().map(|(name, _)| name).collect(),
            dependencies: c.dependencies(),
            hash: c.hash(),
        })
        .collect()
}
