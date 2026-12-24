//! The rules that read `html!` and Rust tokens.

use std::collections::BTreeMap;
use std::path::Path;

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use super::Finding;
use super::markup::{self, Element, Node, literal};
use crate::{Error, catalog};

/// Colour value to the tokens that have it in light and dark alike.
pub(super) type Tokens = BTreeMap<String, Vec<String>>;

/// The colours `theme` gives to tokens with the same value on both sides.
pub(super) fn plain_tokens(theme: &Path) -> Result<Tokens, Error> {
    let css = std::fs::read_to_string(theme).map_err(|source| Error::Io {
        path: theme.to_path_buf(),
        source,
    })?;
    let mut tokens = Tokens::new();
    for line in css.lines() {
        let Some((name, value)) = line.trim().split_once(':') else {
            continue;
        };
        if !name.starts_with("--cn-") {
            continue;
        }
        let value = value.trim().trim_end_matches(';');
        let colour = match value
            .strip_prefix("light-dark(")
            .and_then(|v| v.strip_suffix(')'))
            .and_then(|v| v.split_once(','))
        {
            Some((light, dark)) if light.trim() == dark.trim() => light.trim(),
            Some(_) => continue,
            None => value,
        };
        if colour.starts_with('#') {
            tokens
                .entry(colour.to_ascii_lowercase())
                .or_default()
                .push(name.to_owned());
        }
    }
    Ok(tokens)
}

/// Gives a colour finding its replacement, if exactly one token has that colour.
///
/// The page looks the same with the app's theme; another theme may then colour it, which
/// is what the token is for.
pub(super) fn use_token(finding: &mut Finding, tokens: &Tokens) {
    let Some(colour) = finding.message.split('`').nth(1) else {
        return;
    };
    if let Some([token]) = tokens.get(&colour.to_ascii_lowercase()).map(Vec::as_slice) {
        finding.fix = format!("use `var({token})`; `chadcn check --fix` does it");
        finding.edit = Some((colour.to_owned(), format!("var({token})")));
    }
}

/// One view, for counting its main actions.
struct View {
    name: String,
    primaries: Vec<usize>,
}

struct File<'a> {
    path: &'a Path,
    installed: &'a [&'a str],
    tokens: &'a Tokens,
    findings: &'a mut Vec<Finding>,
}

pub(super) fn markup(
    path: &Path,
    source: &str,
    installed: &[&str],
    tokens: &Tokens,
    findings: &mut Vec<Finding>,
) {
    let mut file = File {
        path,
        installed,
        tokens,
        findings,
    };
    match source.parse::<TokenStream>() {
        Ok(stream) => {
            let mut view = View {
                name: "this file".to_owned(),
                primaries: Vec::new(),
            };
            file.rust(&stream.into_iter().collect::<Vec<_>>(), &mut view);
            file.close(&view);
        }
        Err(error) => file.report(
            error.span().start().line,
            "syntax",
            format!("not readable as Rust: {error}"),
            "run `cargo check`".to_owned(),
        ),
    }
}

fn is_punct(token: Option<&TokenTree>, wanted: char) -> bool {
    matches!(token, Some(TokenTree::Punct(p)) if p.as_char() == wanted)
}

fn is_ident(token: Option<&TokenTree>, wanted: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(i)) if i == wanted)
}

impl File<'_> {
    fn report(&mut self, line: usize, rule: &'static str, message: String, fix: String) {
        self.findings.push(Finding {
            file: self.path.to_path_buf(),
            line,
            rule,
            message,
            fix,
            edit: None,
        });
    }

    fn close(&mut self, view: &View) {
        for &line in view.primaries.iter().skip(1) {
            self.report(
                line,
                "many-primary",
                format!(
                    "{} main actions in {}; the first is on line {}",
                    view.primaries.len(),
                    view.name,
                    view.primaries[0]
                ),
                "keep `Variant::Primary` on one and use the default variant for the others"
                    .to_owned(),
            );
        }
    }

    /// Walks Rust: finds `html!`, function boundaries, empty labels and primary buttons.
    fn rust(&mut self, tokens: &[TokenTree], view: &mut View) {
        let mut at = 0;
        while at < tokens.len() {
            let next = tokens.get(at + 1);
            match &tokens[at] {
                TokenTree::Ident(ident) if ident == "fn" => {
                    let name = next.map(ToString::to_string).unwrap_or_default();
                    let body = tokens[at..].iter().position(|t| {
                        matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)
                            || is_punct(Some(t), ';')
                    });
                    if let Some(body) = body {
                        let mut own = View {
                            name: format!("`fn {name}`"),
                            primaries: Vec::new(),
                        };
                        self.rust_group(&tokens[at + body], &mut own);
                        self.close(&own);
                        at += body;
                    }
                }
                // A dialog is a view of its own, up to the end of the expression.
                TokenTree::Ident(ident) if ident == "Dialog" && is_punct(next, ':') => {
                    let end = tokens[at..]
                        .iter()
                        .position(|t| is_punct(Some(t), ';') || is_punct(Some(t), ','))
                        .map_or(tokens.len(), |end| at + end);
                    let mut own = View {
                        name: "one dialog".to_owned(),
                        primaries: Vec::new(),
                    };
                    self.rust(&tokens[at + 1..end], &mut own);
                    self.close(&own);
                    at = end;
                    continue;
                }
                TokenTree::Ident(ident) if ident == "html" && is_punct(next, '!') => {
                    if let Some(TokenTree::Group(body)) = tokens.get(at + 2) {
                        for node in markup::parse(body.stream()) {
                            self.node(&node, view, false);
                        }
                        at += 2;
                    }
                }
                TokenTree::Ident(ident) if ident == "Label" => {
                    if let Some(TokenTree::Group(group)) = next
                        && group.stream().into_iter().next().and_then(|t| literal(&t))
                            == Some(String::new())
                    {
                        self.report(
                            ident.span().start().line,
                            "missing-name",
                            "`Label(\"\")` names nothing".to_owned(),
                            "write what the control does or holds".to_owned(),
                        );
                    }
                }
                TokenTree::Ident(ident) if ident == "variant" => {
                    if let Some(TokenTree::Group(group)) = next {
                        let argument: Vec<TokenTree> = group.stream().into_iter().collect();
                        let n = argument.len();
                        if n >= 4
                            && is_ident(argument.get(n - 4), "Variant")
                            && is_ident(argument.get(n - 1), "Primary")
                        {
                            view.primaries.push(ident.span().start().line);
                        }
                    }
                }
                token @ TokenTree::Group(_) => self.rust_group(token, view),
                _ => {}
            }
            at += 1;
        }
    }

    fn rust_group(&mut self, token: &TokenTree, view: &mut View) {
        if let TokenTree::Group(group) = token {
            self.rust(&group.stream().into_iter().collect::<Vec<_>>(), view);
        }
    }

    fn node(&mut self, node: &Node, view: &mut View, in_label: bool) {
        match node {
            Node::Text(_) => {}
            Node::Splice(expression) => {
                self.rust(&expression.clone().into_iter().collect::<Vec<_>>(), view);
            }
            Node::Element(element) => {
                self.element(element, view, in_label);
                let in_label = in_label || element.name == "label";
                for child in &element.children {
                    // A `button` directly in a `select` is that control's closed face
                    // (`appearance: base-select`), not a button of the page.
                    let face = element.name == "select"
                        && matches!(child, Node::Element(c) if c.name == "button");
                    if !face {
                        self.node(child, view, in_label);
                    }
                }
            }
        }
    }

    fn element(&mut self, element: &Element, view: &mut View, in_label: bool) {
        let name = element.name.as_str();
        let line = element.line;
        let kind = element.attr("type").flatten();
        let named = element.attr("aria-label").is_some_and(|v| v != Some(""))
            || element.attr("aria-labelledby").is_some()
            || element.attr("title").is_some_and(|v| v != Some(""));
        if element.classes.iter().any(|c| c == "cn-button-primary") {
            view.primaries.push(line);
        }
        for (attr, value) in &element.attrs {
            if matches!(attr.as_str(), "style" | "fill" | "stroke" | "color")
                && let Some(colour) = value.as_deref().and_then(chadcn::check::colour)
            {
                let mut finding = Finding {
                    file: self.path.to_path_buf(),
                    line,
                    rule: "raw-colour",
                    message: format!("colour `{colour}` outside theme.css"),
                    fix: "use `var(--cn-…)`; if no token fits, add one to theme.css".to_owned(),
                    edit: None,
                };
                use_token(&mut finding, self.tokens);
                self.findings.push(finding);
            }
        }

        // Markup that already takes chadcn's classes is the documented way to write what a
        // component cannot, such as an attribute whose name is built at run time.
        let styled = element.classes.iter().any(|c| c.starts_with("cn-"));
        let text = has_text(&element.children);
        if !styled && let Some((component, type_name)) = catalog::covering(name, kind, text) {
            let install = if self.installed.contains(&component) {
                String::new()
            } else {
                format!("run `chadcn add {}`, then ", component.replace('_', "-"))
            };
            self.report(
                line,
                "raw-element",
                format!("a `{name}` written by hand; `{type_name}` covers it"),
                format!(
                    "{install}use `ui::{component}::{type_name}` (`chadcn describe {component}`)"
                ),
            );
        }

        let unnamed = match name {
            "img" => element.attr("alt").is_none(),
            "button" | "summary" => !named && !text,
            "a" => element.attr("href").is_some() && !named && !text,
            "input" if matches!(kind, Some("hidden" | "submit" | "reset")) => false,
            "input" if matches!(kind, Some("button")) => !named && element.attr("value").is_none(),
            // An `id` may be what a `label` elsewhere points at.
            "input" | "select" | "textarea" => !named && !in_label && element.attr("id").is_none(),
            _ => false,
        };
        if unnamed {
            let fix = match name {
                "img" => "add `alt=\"what it shows\"`, or `alt=\"\"` if it is decoration",
                "button" | "a" | "summary" => {
                    "add visible text, or `aria-label=\"what it does\"` (`IconButton` requires one)"
                }
                _ => "give it a `label`, or use `Input`, which requires one",
            };
            self.report(
                line,
                "missing-name",
                format!("`{name}` has no accessible name"),
                fix.to_owned(),
            );
        }
    }
}

/// Whether something in `nodes` can name the element around it. A splice can unless it is
/// plainly an icon.
fn has_text(nodes: &[Node]) -> bool {
    nodes.iter().any(|node| match node {
        Node::Text(text) => !text.trim().is_empty(),
        Node::Splice(expression) => !expression.clone().into_iter().any(
            |t| matches!(t, TokenTree::Ident(i) if i == "icon" || i.to_string().ends_with("ICON")),
        ),
        Node::Element(e) if e.attr("aria-hidden").is_some() => false,
        Node::Element(e) => {
            e.attr("aria-label").is_some()
                || e.attr("alt").is_some_and(|alt| alt != Some(""))
                || has_text(&e.children)
        }
    })
}
