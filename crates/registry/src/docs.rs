//! Short text about components, for a reader with little room: an agent's context.

use std::fmt::Write as _;

use crate::{App, Description, Error, catalog, describe_all};

/// Everything an agent needs to use the components installed in `app`, read from the
/// app's own copies, so its changes are in it.
///
/// # Errors
/// If a copy cannot be read or is not Rust any more.
pub fn installed(app: &App) -> Result<Vec<Description>, Error> {
    app.installed().map(|name| app.describe(name)).collect()
}

/// The descriptions of [`installed`] as one compact text.
///
/// # Errors
/// As [`installed`].
pub fn for_llm(app: &App) -> Result<String, Error> {
    let mut out = String::from(
        "# chadcn components of this app\n\
         Paths are `ui::<module>::<Type>`. Components are maud values: `(Button::new(\"Save\"))` \
         inside `html!`. `attr`, `flag` and `class` need `use chadcn::Attributes;`. \
         `Label(\"..\")` is `chadcn::Label`, an accessible name. Run `chadcn check` after \
         writing and `chadcn look <url>` to see the page.\n",
    );
    let installed = installed(app)?;
    for description in &installed {
        out.push('\n');
        component(&mut out, description, Length::Short);
    }
    let missing: Vec<&str> = catalog::COMPONENTS
        .iter()
        .map(|c| c.name)
        .filter(|name| !installed.iter().any(|d| d.name == *name))
        .collect();
    if !missing.is_empty() {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            out,
            "\nNot installed, add with `chadcn add <name>`: {}",
            missing.join(", ")
        );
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

/// Words that mean the same when someone says what they need.
const SYNONYMS: [&[&str]; 9] = [
    &["pick", "choose", "choice", "select", "option"],
    &["modal", "popup", "dialog", "confirm"],
    &[
        "notify",
        "notification",
        "toast",
        "message",
        "announce",
        "tell",
        "worked",
        "saved",
        "finished",
        "failed",
        "happened",
    ],
    &["empty", "nothing", "yet"],
    &["list", "row", "data", "table", "column"],
    &["on", "off", "toggle", "switch", "enable"],
    &["type", "enter", "input", "field", "form", "text"],
    &["action", "button", "submit", "press", "click"],
    &["status", "state", "badge", "tag"],
];

const STOPWORDS: [&str; 24] = [
    "a",
    "an",
    "the",
    "of",
    "to",
    "for",
    "in",
    "on",
    "one",
    "two",
    "three",
    "or",
    "and",
    "with",
    "is",
    "it",
    "that",
    "something",
    "someone",
    "my",
    "i",
    "some",
    "user",
    "show",
];

fn words(text: &str) -> impl Iterator<Item = String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| {
            let w = w.to_lowercase();
            // Enough to match a plural.
            match w.strip_suffix('s') {
                Some(stem) if stem.len() > 2 && !stem.ends_with('s') => stem.to_owned(),
                _ => w,
            }
        })
}

/// The components that fit `need`, such as "pick one of three options", best first.
///
/// # Errors
/// If a registry source cannot be described.
pub fn search(need: &str) -> Result<Vec<Description>, Error> {
    let mut wanted: Vec<String> = words(need)
        .filter(|w| !STOPWORDS.contains(&w.as_str()))
        .collect();
    let same: Vec<String> = SYNONYMS
        .iter()
        .filter(|group| wanted.iter().any(|w| group.contains(&w.as_str())))
        .flat_map(|group| group.iter().map(|w| (*w).to_owned()))
        .collect();
    wanted.extend(same);
    wanted.sort_unstable();
    wanted.dedup();

    let mut scored: Vec<(usize, Description)> = describe_all()?
        .into_iter()
        .filter_map(|d| {
            let types: Vec<&str> = d
                .types
                .iter()
                .flat_map(|t| [t.name.as_str(), t.doc.as_str()])
                .collect();
            // Where a word is found says how much it means. `use_instead` is left out:
            // it names what the component is not.
            let places = [
                (8, format!("{} {}", d.name, types.join(" "))),
                (4, d.purpose.clone()),
                (3, d.use_when.join(" ")),
            ];
            let score = places
                .iter()
                .map(|(weight, text)| {
                    let has: Vec<String> = words(text).collect();
                    weight * wanted.iter().filter(|w| has.contains(w)).count()
                })
                .sum();
            (score > 0).then_some((score, d))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.name.cmp(b.1.name)));
    Ok(scored.into_iter().take(4).map(|(_, d)| d).collect())
}
