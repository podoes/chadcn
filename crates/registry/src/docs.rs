//! Short text about components, for a reader with little room: an agent's context.

use std::fmt::Write as _;

use std::path::Path;

use crate::{App, Description, Error, catalog};

/// Every component as the app in `root` has it: its copy where it ejected one, so its
/// changes are in it. The library's where there is no app.
///
/// # Errors
/// If a copy cannot be read or is not Rust any more.
pub fn all(root: &Path) -> Result<Vec<Description>, Error> {
    let app = app(root)?;
    catalog::COMPONENTS
        .iter()
        .map(|c| one(app.as_ref(), c.name))
        .collect()
}

/// The component called `name`, as [`all`] has it.
///
/// # Errors
/// As [`all`], and if there is no such component.
pub fn find_one(root: &Path, name: &str) -> Result<Description, Error> {
    one(app(root)?.as_ref(), name)
}

fn app(root: &Path) -> Result<Option<App>, Error> {
    match App::open(root) {
        Ok(app) => Ok(Some(app)),
        Err(Error::NotInitialised(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

fn one(app: Option<&App>, name: &str) -> Result<Description, Error> {
    match app {
        Some(app) => app.describe(name),
        None => crate::describe(name),
    }
}

/// The descriptions of [`all`] as one compact text.
///
/// # Errors
/// As [`all`].
pub fn for_llm(root: &Path) -> Result<String, Error> {
    let mut out = String::from(
        "# chadcn components of this app\n\
         Paths are `ui::<module>::<Type>`. Components are maud values: `(Button::new(\"Save\"))` \
         inside `html!`. `attr`, `flag` and `class` need `use chadcn::Attributes;`. \
         `Label(\"..\")` is `chadcn::Label`, an accessible name. Run `chadcn check` after \
         writing and `chadcn look <url>` to see the page.\n",
    );
    for description in all(root)? {
        out.push('\n');
        component(&mut out, &description, Length::Short);
    }
    Ok(out)
}

/// How much [`component`] says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Length {
    /// What it is for, how to build it and one example.
    Short,
    /// Also accessibility, what each property does and every example.
    Full,
}

/// Appends one component.
pub fn component(out: &mut String, d: &Description, length: Length) {
    let full = length == Length::Full;
    // Writing to a `String` cannot fail.
    let _ = writeln!(out, "## {}: {}", d.name, d.purpose);
    let mut lists = vec![("Use", &d.use_when), ("Instead", &d.use_instead)];
    if full {
        lists.push(("Accessibility", &d.accessibility));
    }
    for (title, list) in lists {
        if !list.is_empty() {
            let _ = writeln!(out, "{title}: {}", list.join(" "));
        }
    }
    for ty in &d.types {
        let constructors: Vec<String> = ty
            .constructors
            .iter()
            .map(|c| {
                let params: Vec<String> = c
                    .required
                    .iter()
                    .map(|p| format!("{}: {}", p.name, p.ty))
                    .collect();
                format!("{}::{}({})", ty.name, c.name, params.join(", "))
            })
            .collect();
        if !constructors.is_empty() {
            let _ = writeln!(out, "{}", constructors.join(" | "));
        }
        if full {
            for p in &ty.properties {
                let _ = writeln!(
                    out,
                    "  .{}({}) {} Default: {}.",
                    p.name,
                    p.types.join(", "),
                    p.doc.lines().next().unwrap_or_default(),
                    p.default
                );
            }
        } else if !ty.properties.is_empty() {
            let methods: Vec<String> = ty
                .properties
                .iter()
                .map(|p| format!(".{}({})", p.name, p.types.join(", ")))
                .collect();
            let _ = writeln!(out, "  {}", methods.join(" "));
        }
    }
    for variants in &d.variants {
        let values: Vec<String> = variants
            .values
            .iter()
            .map(|v| {
                if v.default {
                    format!("{} (default)", v.name)
                } else {
                    v.name.clone()
                }
            })
            .collect();
        let _ = writeln!(out, "{}: {}", variants.name, values.join(" | "));
    }
    let shown = if full { d.examples.len() } else { 1 };
    for example in d.examples.iter().take(shown) {
        out.push_str("```rust\n");
        for line in example.lines() {
            // Lines rustdoc hides, and assertions that only prove the example.
            let code = line.trim_start();
            if code == "#" || code.starts_with("# ") || code.starts_with("assert") {
                continue;
            }
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("```\n");
    }
}
