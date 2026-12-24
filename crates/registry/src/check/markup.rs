//! Just enough of maud's syntax to know which elements a page writes: names, classes,
//! attributes and what is inside. Control flow is flattened into its parent, since a rule
//! holds in every branch.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

pub(super) enum Node {
    Element(Element),
    /// Literal text.
    Text(String),
    /// A spliced Rust expression, `(..)`.
    Splice(TokenStream),
}

pub(super) struct Element {
    pub(super) name: String,
    pub(super) line: usize,
    pub(super) classes: Vec<String>,
    /// Name and, when it is written as a literal, value.
    pub(super) attrs: Vec<(String, Option<String>)>,
    pub(super) children: Vec<Node>,
}

impl Element {
    pub(super) fn has(&self, name: &str) -> bool {
        self.attrs.iter().any(|(n, _)| n == name)
    }

    /// The value of `name`, if it is written as a literal.
    pub(super) fn value(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| v.as_deref())
    }

    /// Whether `name` is there and not written as empty.
    pub(super) fn says(&self, name: &str) -> bool {
        self.has(name) && self.value(name) != Some("")
    }
}

/// The nodes of the inside of an `html!` invocation.
pub(super) fn parse(body: TokenStream) -> Vec<Node> {
    let mut nodes = Vec::new();
    let mut parser = Parser {
        tokens: body.into_iter().collect(),
        at: 0,
    };
    parser.nodes(&mut nodes);
    nodes
}

struct Parser {
    tokens: Vec<TokenTree>,
    at: usize,
}

/// The text of a string literal, or the digits of another one.
pub(super) fn literal(token: &TokenTree) -> Option<String> {
    let TokenTree::Literal(literal) = token else {
        return None;
    };
    let text = literal.to_string();
    let inner = text
        .strip_prefix('r')
        .map_or(text.as_str(), |raw| raw.trim_matches('#'));
    Some(
        inner
            .strip_prefix('"')
            .and_then(|t| t.strip_suffix('"'))
            .unwrap_or(&text)
            .to_owned(),
    )
}

impl Parser {
    fn punct(&self, at: usize) -> Option<char> {
        match self.tokens.get(at) {
            Some(TokenTree::Punct(p)) => Some(p.as_char()),
            _ => None,
        }
    }

    fn nodes(&mut self, out: &mut Vec<Node>) {
        while let Some(token) = self.tokens.get(self.at).cloned() {
            match token {
                TokenTree::Literal(_) => {
                    out.extend(literal(&token).map(Node::Text));
                    self.at += 1;
                }
                TokenTree::Group(group) => {
                    match group.delimiter() {
                        Delimiter::Parenthesis => out.push(Node::Splice(group.stream())),
                        Delimiter::Brace => out.extend(parse(group.stream())),
                        _ => {}
                    }
                    self.at += 1;
                }
                TokenTree::Punct(p) if p.as_char() == '@' => self.control(out),
                TokenTree::Punct(p) if matches!(p.as_char(), '.' | '#') => {
                    let line = p.span().start().line;
                    out.push(Node::Element(self.element("div".to_owned(), line)));
                }
                TokenTree::Ident(ident) => {
                    let line = ident.span().start().line;
                    self.at += 1;
                    let name = self.rest_of_name(ident.to_string());
                    out.push(Node::Element(self.element(name, line)));
                }
                TokenTree::Punct(_) => self.at += 1,
            }
        }
    }

    /// `@if`, `@for`, `@let`, `@match`, `@else`.
    fn control(&mut self, out: &mut Vec<Node>) {
        self.at += 1;
        let keyword = match self.tokens.get(self.at) {
            Some(TokenTree::Ident(ident)) => ident.to_string(),
            _ => return,
        };
        if keyword == "let" {
            while self.at < self.tokens.len() && self.punct(self.at) != Some(';') {
                self.at += 1;
            }
            return;
        }
        while let Some(token) = self.tokens.get(self.at) {
            self.at += 1;
            if let TokenTree::Group(group) = token
                && group.delimiter() == Delimiter::Brace
            {
                if keyword == "match" {
                    out.extend(arms(group.stream()));
                } else {
                    out.extend(parse(group.stream()));
                }
                return;
            }
        }
    }

    /// Joins `data-on:click` and the like.
    fn rest_of_name(&mut self, mut name: String) -> String {
        while let Some(joint @ ('-' | ':')) = self.punct(self.at)
            && let Some(next @ (TokenTree::Ident(_) | TokenTree::Literal(_))) =
                self.tokens.get(self.at + 1)
        {
            name.push(joint);
            name.push_str(&next.to_string());
            self.at += 2;
        }
        name
    }

    /// The classes and attributes after an element's name, then its body.
    fn element(&mut self, name: String, line: usize) -> Element {
        let mut element = Element {
            name,
            line,
            classes: Vec::new(),
            attrs: Vec::new(),
            children: Vec::new(),
        };
        while let Some(token) = self.tokens.get(self.at).cloned() {
            self.at += 1;
            match token {
                TokenTree::Punct(p) if p.as_char() == ';' => break,
                TokenTree::Punct(p) if matches!(p.as_char(), '.' | '#') => {
                    let id = p.as_char() == '#';
                    let value = match self.tokens.get(self.at).cloned() {
                        Some(TokenTree::Ident(ident)) => {
                            self.at += 1;
                            Some(self.rest_of_name(ident.to_string()))
                        }
                        Some(token) => {
                            self.at += 1;
                            literal(&token)
                        }
                        None => None,
                    };
                    if id {
                        element.attrs.push(("id".to_owned(), value));
                    } else {
                        element.classes.extend(value);
                    }
                }
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    element.children = parse(group.stream());
                    break;
                }
                // `[condition]` after a class or an attribute.
                TokenTree::Group(_) => {}
                TokenTree::Ident(ident) => {
                    let name = self.rest_of_name(ident.to_string());
                    self.attribute(&mut element, name);
                }
                TokenTree::Literal(_) => {
                    let name = literal(&token).unwrap_or_default();
                    self.attribute(&mut element, name);
                }
                TokenTree::Punct(_) => {}
            }
        }
        element
    }

    fn attribute(&mut self, element: &mut Element, name: String) {
        let mut value = None;
        if self.punct(self.at) == Some('?') {
            self.at += 1;
        } else if self.punct(self.at) == Some('=') {
            value = self.tokens.get(self.at + 1).and_then(literal);
            self.at += 2;
        }
        if name == "class"
            && let Some(value) = &value
        {
            element
                .classes
                .extend(value.split_whitespace().map(str::to_owned));
        }
        element.attrs.push((name, value));
    }
}

/// The bodies of `@match` arms: the node that follows each `=>`.
fn arms(body: TokenStream) -> Vec<Node> {
    let mut nodes = Vec::new();
    let mut tokens = body.into_iter().peekable();
    while let Some(token) = tokens.next() {
        let arrow = matches!(&token, TokenTree::Punct(p) if p.as_char() == '=')
            && matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '>');
        if !arrow {
            continue;
        }
        tokens.next();
        let mut node = Vec::new();
        for token in tokens.by_ref() {
            let single =
                node.is_empty() && matches!(token, TokenTree::Group(_) | TokenTree::Literal(_));
            // An element ends with its body or a `;`; `name={..}` is not the body.
            let value = matches!(node.last(), Some(TokenTree::Punct(p)) if p.as_char() == '=');
            let end = single
                || (!value
                    && matches!(&token, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace))
                || matches!(&token, TokenTree::Punct(p) if p.as_char() == ';');
            node.push(token);
            if end {
                break;
            }
        }
        nodes.extend(parse(node.into_iter().collect()));
    }
    nodes
}
