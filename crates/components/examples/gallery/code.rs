//! The code of a gallery state, cut from the `examples.rs` that draws it, so that what a
//! page shows is what it runs.

/// The code of `state`: the imports it needs, the body of its function, then the helpers of
/// the file it uses.
/// What only the gallery needs is left out.
pub(crate) fn of_state(examples: &str, state: &str) -> Option<String> {
    let (_, rest) = examples.split_once(&format!("(\"{state}\", "))?;
    let function = rest.split(')').next()?;
    let (_, after) = examples.split_once("STATES")?;
    let (_, after) = after.split_once("];")?;
    let items = items(after);
    let (_, source) = items.iter().find(|(name, _)| *name == function)?;
    let mut code = without_layout(&body(source)?);
    let mut used = vec![function];
    while let Some((name, item)) = items
        .iter()
        .find(|(name, item)| !used.contains(name) && uses(&code, name, item))
    {
        used.push(name);
        code.push_str("\n\n");
        code.push_str(&without_layout(item));
    }
    let mut code = code.replace(".flag(\"data-gallery-focus\")", "");
    while let Some(at) = code.find(" class=\"g-") {
        let end = code[at + 8..].find('"').map_or(code.len(), |n| at + 9 + n);
        code.replace_range(at..end, "");
    }
    Some(format!("{}\n{code}", imports(examples, &code)))
}

/// The example of a component's documentation as an app writes it: without the line that
/// tests it, and with the app's own path to the component.
pub(crate) fn of_docs(example: &str) -> String {
    let end = example.find("\nassert!").unwrap_or(example.len());
    example[..end]
        .trim_end()
        .replace("chadcn_components::", "crate::ui::")
}

/// The imports of a file that `code` needs, with the app's own path to the components.
fn imports(file: &str, code: &str) -> String {
    let mut needed = String::new();
    let head = file.split("STATES").next().unwrap_or_default();
    for import in head.split("\nuse ").skip(1) {
        let import = import.split(';').next().unwrap_or_default();
        if import.starts_with("crate::") {
            continue;
        }
        let (path, names) = match import.split_once("::{") {
            Some((path, names)) => (path, names.trim_end_matches('}')),
            None => import.rsplit_once("::").unwrap_or(("", import)),
        };
        let names: Vec<&str> = names
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty() && needs(code, path, name))
            .collect();
        let path = path.replace("chadcn_components", "crate::ui");
        match names.as_slice() {
            [] => {}
            ["self"] => needed.push_str(&format!("use {path};\n")),
            [name] => needed.push_str(&format!("use {path}::{name};\n")),
            names => needed.push_str(&format!("use {path}::{{{}}};\n", names.join(", "))),
        }
    }
    needed
}

/// Whether `code` needs `name` from `path`. A trait is needed for its methods.
fn needs(code: &str, path: &str, name: &str) -> bool {
    let name = match name {
        "Attributes" => {
            return [".attr(", ".flag(", ".class("]
                .iter()
                .any(|m| code.contains(m));
        }
        "Render" => return code.contains(".render()"),
        "self" => path.rsplit("::").next().unwrap_or(path),
        name => name.rsplit(' ').next().unwrap_or(name),
    };
    names(code, name)
}

/// The functions and constants of a formatted file, by name, without their comments.
fn items(source: &str) -> Vec<(&str, String)> {
    let mut items = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in source.lines() {
        if lines.is_empty() && !line.starts_with("fn ") && !line.starts_with("const ") {
            continue;
        }
        lines.push(line);
        if line.starts_with(['}', ']']) || (!line.starts_with(' ') && line.ends_with(';')) {
            let name = lines[0].split([' ', '(', ':', '<']).nth(1);
            items.push((name.unwrap_or_default(), lines.join("\n")));
            lines.clear();
        }
    }
    items
}

/// Whether `code` calls or passes on the function, or names the constant, that `item` defines.
fn uses(code: &str, name: &str, item: &str) -> bool {
    if !item.starts_with("fn ") {
        return names(code, name);
    }
    mentions(code, name).any(|(before, after)| {
        after.starts_with('(') || (before.ends_with('(') && after.starts_with(')'))
    })
}

fn names(code: &str, name: &str) -> bool {
    mentions(code, name).next().is_some()
}

/// What is before and after each place where `name` is a word of its own: not a method, nor
/// what another path leads to.
fn mentions<'a>(code: &'a str, name: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(name)
        .map(|(at, _)| (&code[..at], &code[at + name.len()..]))
        .filter(move |(before, after)| {
            !before.ends_with(|c| in_word(c) || c == '.' || c == ':') && !after.starts_with(in_word)
        })
}

/// What is between a function's braces.
fn body(function: &str) -> Option<String> {
    let (_, inside) = function.split_once("{\n")?;
    Some(dedent(inside.strip_suffix('}')?.trim_end()))
}

/// `code` without the gallery's `row` and `column` around the components.
fn without_layout(code: &str) -> String {
    let mut code = code.to_owned();
    while let Some((at, open)) = ["column(", "row("].iter().find_map(|call| {
        let mut calls = code.match_indices(call).map(|(at, _)| at);
        let at = calls
            .find(|&at| !code[..at].ends_with(|c: char| c.is_alphanumeric() || "._".contains(c)))?;
        Some((at, at + call.len()))
    }) {
        let Some(close) = closing(&code[open..]).map(|n| open + n) else {
            break;
        };
        let argument = &code[open..close];
        let argument = if argument.starts_with('\n') {
            dedent(argument.trim_end().trim_end_matches(','))
        } else {
            argument.to_owned()
        };
        let argument = argument.trim_start().trim_start_matches('&');
        code.replace_range(at..=close, argument);
    }
    code
}

/// Where the bracket closes that was open before `code`.
fn closing(code: &str) -> Option<usize> {
    let mut depth = 0_usize;
    let mut in_text = false;
    let mut escaped = false;
    for (at, c) in code.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = in_text,
            '"' => in_text = !in_text,
            '(' if !in_text => depth += 1,
            ')' if !in_text && depth == 0 => return Some(at),
            ')' if !in_text => depth -= 1,
            _ => {}
        }
    }
    None
}

fn dedent(code: &str) -> String {
    let lines = code.lines().map(|l| l.strip_prefix("    ").unwrap_or(l));
    lines.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod test {
    use super::{of_docs, of_state};

    const FILE: &str = r#"
use chadcn::{Attributes, Label};
use chadcn_components::button::{Button, Size};
use maud::{Markup, Render, html};

use crate::states::Example;
pub(crate) const STATES: &[Example] = &[("plain", plain), ("focus", focus), ("lines", lines)];

const DAYS: [u8; 2] = [
    1, 2,
];

// Only the gallery cares.
fn helper(name: &str) -> Markup {
    row(&html! { (name) (DAYS.len()) })
}

fn plain() -> Markup {
    row(&html! {
        (Button::new("Go"))
    })
}

fn focus() -> Markup {
    let name = "x";
    column(&html! {
        (helper(name)
            .also(row(&html! { ")" })).flag("data-gallery-focus"))
    })
}

fn lines() -> Markup {
    column(
        &Chart::new()
            .render(),
    )
}
"#;

    #[test]
    fn a_state_shows_its_body_and_the_helpers_it_uses() {
        let code = |state| of_state(FILE, state).unwrap();
        assert_eq!(
            code("plain"),
            "use crate::ui::button::Button;\nuse maud::html;\n\nhtml! {\n    (Button::new(\"Go\"))\n}"
        );
        assert_eq!(
            code("lines"),
            "use maud::Render;\n\nChart::new()\n    .render()"
        );
        assert_eq!(
            code("focus"),
            "use maud::{Markup, html};\n\nlet name = \"x\";\nhtml! {\n    (helper(name)\n        .also(html! { \")\" }))\n}\n\n\
             fn helper(name: &str) -> Markup {\n    html! { (name) (DAYS.len()) }\n}\n\n\
             const DAYS: [u8; 2] = [\n    1, 2,\n];"
        );
        assert_eq!(of_state(FILE, "missing"), None);
    }

    #[test]
    fn a_documented_example_ends_before_its_test() {
        assert_eq!(
            of_docs("use chadcn_components::tag::Tag;\nassert!(true);"),
            "use crate::ui::tag::Tag;"
        );
    }
}
