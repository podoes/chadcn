//! The description of a component, read from its source so it cannot drift from it.
//!
//! | Field | Comes from |
//! |---|---|
//! | `purpose` | the first paragraph of the module docs |
//! | `use_when`, `use_instead`, `accessibility` | the lists under those module doc headings |
//! | `examples` | the module's doc tests, compiled and run by `cargo test` |
//! | `types` | the public structs, their constructors (required) and builder methods, also those from a `macro_rules!` without arguments in the same file |
//! | property `default` | what the constructor puts in the field the method sets |
//! | `variants` | the public enums and their `#[default]` |
//! | `tokens`, `dependencies` | the stylesheet and the imports |

use std::collections::BTreeMap;

use proc_macro2::TokenTree;
use quote::{ToTokens, quote};
use serde::Serialize;
use syn::{
    Attribute, Expr, FnArg, ImplItem, Item, ItemImpl, Pat, Stmt, Type as SynType, Visibility,
};

use crate::Error;
use crate::catalog::{self, COMPONENTS, Component, component};

/// Everything known about one component.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Description {
    /// The name.
    pub name: &'static str,
    /// One line.
    pub purpose: String,
    /// When to reach for it.
    pub use_when: Vec<String>,
    /// When to use something else, and what.
    pub use_instead: Vec<String>,
    /// What it guarantees and what the caller must do.
    pub accessibility: Vec<String>,
    /// The Rust types that make it up.
    pub types: Vec<Type>,
    /// The enums its properties take.
    pub variants: Vec<Variants>,
    /// The CSS tokens its stylesheet reads.
    pub tokens: Vec<String>,
    /// The other components it uses.
    pub dependencies: Vec<&'static str>,
    /// Compiled examples.
    pub examples: Vec<String>,
}

/// A component type.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Type {
    /// The type name.
    pub name: String,
    /// What it is.
    pub doc: String,
    /// The value of `data-ui` is on its root element; this says whether extra HTML
    /// attributes can be added with `attr`, `flag` and `class`.
    pub attributes: bool,
    /// The ways to build it.
    pub constructors: Vec<Constructor>,
    /// Everything optional.
    pub properties: Vec<Property>,
}

/// A constructor; its parameters are the required properties.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Constructor {
    /// The function.
    pub name: String,
    /// What it builds.
    pub doc: String,
    /// The required properties.
    pub required: Vec<Parameter>,
}

/// A required value.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Parameter {
    /// Its name.
    pub name: String,
    /// Its Rust type.
    #[serde(rename = "type")]
    pub ty: String,
}

/// An optional property, set by a builder method.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Property {
    /// The method.
    pub name: String,
    /// What it does.
    pub doc: String,
    /// The parameter types; empty for a switch such as `required()`.
    pub types: Vec<String>,
    /// The value without the call.
    pub default: String,
    /// May be called several times, each adding one more.
    pub repeats: bool,
    /// Takes markup: a slot.
    pub slot: bool,
}

/// An enum.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Variants {
    /// The enum.
    pub name: String,
    /// What it chooses.
    pub doc: String,
    /// Its values.
    pub values: Vec<Variant>,
}

/// One value of an enum.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Variant {
    /// The variant.
    pub name: String,
    /// What it means.
    pub doc: String,
    /// Used when nothing is chosen.
    pub default: bool,
}

/// Describes the component called `name`.
///
/// # Errors
/// If there is no such component, or its source lacks a part of the description.
pub fn describe(name: &str) -> Result<Description, Error> {
    from_registry(component(name)?)
}

/// Describes every component.
///
/// # Errors
/// If a source lacks a part of the description.
pub fn describe_all() -> Result<Vec<Description>, Error> {
    COMPONENTS.iter().map(from_registry).collect()
}

/// A registry component, which must have every part of a description.
fn from_registry(source: &'static Component) -> Result<Description, Error> {
    let description = from_source(source, source.rust, source.css)?;
    for (missing, empty) in [
        (
            "a first paragraph saying what it is",
            description.purpose.is_empty(),
        ),
        ("a `## Use when` list", description.use_when.is_empty()),
        (
            "a `## Use instead` list",
            description.use_instead.is_empty(),
        ),
        (
            "an `## Accessibility` list",
            description.accessibility.is_empty(),
        ),
        ("two examples", description.examples.len() < 2),
    ] {
        if empty {
            return Err(Error::Source {
                component: source.name,
                problem: format!("add {missing} to the module docs"),
            });
        }
    }
    Ok(description)
}

/// Describes `rust` and `css`, the registry's or an app's copy of `source`.
pub(crate) fn from_source(
    source: &'static Component,
    rust: &str,
    css: Option<&str>,
) -> Result<Description, Error> {
    let fail = |problem: String| Error::Source {
        component: source.name,
        problem,
    };
    let file = syn::parse_file(rust).map_err(|e| fail(e.to_string()))?;
    let docs = Docs::read(&doc(&file.attrs));
    let mut types = BTreeMap::new();
    let mut order = Vec::new();
    let mut variants = Vec::new();
    for item in &file.items {
        match item {
            Item::Struct(item) if matches!(item.vis, Visibility::Public(_)) => {
                order.push(item.ident.to_string());
                types.insert(
                    item.ident.to_string(),
                    Type {
                        name: item.ident.to_string(),
                        doc: doc(&item.attrs),
                        attributes: false,
                        constructors: Vec::new(),
                        properties: Vec::new(),
                    },
                );
            }
            Item::Enum(item) if matches!(item.vis, Visibility::Public(_)) => {
                variants.push(Variants {
                    name: item.ident.to_string(),
                    doc: doc(&item.attrs),
                    values: item
                        .variants
                        .iter()
                        .map(|v| Variant {
                            name: v.ident.to_string(),
                            doc: doc(&v.attrs),
                            default: v.attrs.iter().any(|a| a.path().is_ident("default")),
                        })
                        .collect(),
                });
            }
            _ => {}
        }
    }
    let macros = setter_macros(&file.items);
    for item in &file.items {
        let Item::Impl(block) = item else { continue };
        let Some(ty) = types.get_mut(&type_name(&block.self_ty)) else {
            continue;
        };
        if let Some((_, path, _)) = &block.trait_ {
            ty.attributes |= path
                .segments
                .last()
                .is_some_and(|s| s.ident == "Attributes");
            continue;
        }
        // Setters shared through a macro count as written out, after the hand written ones.
        let mut items = block.items.clone();
        for item in &block.items {
            let ImplItem::Macro(call) = item else {
                continue;
            };
            let shared = macros.get(&call.mac.path.to_token_stream().to_string());
            let shared = shared.ok_or_else(|| {
                fail(format!(
                    "`{}!` in an impl needs a `macro_rules!` without arguments in the same file",
                    tidy(&call.mac.path)
                ))
            })?;
            items.extend(shared.iter().cloned());
        }
        methods(ty, &items, &variants);
    }
    let description = Description {
        name: source.name,
        purpose: docs.purpose,
        use_when: docs.use_when,
        use_instead: docs.use_instead,
        accessibility: docs.accessibility,
        types: order.iter().filter_map(|name| types.remove(name)).collect(),
        variants,
        tokens: css.map(catalog::tokens).unwrap_or_default(),
        dependencies: source.dependencies(),
        examples: docs.examples,
    };
    Ok(description)
}

/// The methods of each `macro_rules!` whose one rule takes nothing: `() => { .. }`.
fn setter_macros(items: &[Item]) -> BTreeMap<String, Vec<ImplItem>> {
    items
        .iter()
        .filter_map(|item| {
            let Item::Macro(item) = item else { return None };
            // The rule is `()`, `=`, `>`, then the body.
            let body = item.mac.tokens.clone().into_iter().nth(3)?;
            let TokenTree::Group(body) = body else {
                return None;
            };
            let body = body.stream();
            let block: ItemImpl = syn::parse2(quote!(impl Setters { #body })).ok()?;
            Some((item.ident.as_ref()?.to_string(), block.items))
        })
        .collect()
}

/// Sorts the public methods of an inherent impl into constructors and properties.
fn methods(ty: &mut Type, items: &[ImplItem], variants: &[Variants]) {
    // Field name to the value a constructor starts it with.
    let mut initial = BTreeMap::new();
    for item in items {
        let ImplItem::Fn(method) = item else { continue };
        if !matches!(method.vis, Visibility::Public(_)) {
            continue;
        }
        let name = method.sig.ident.to_string();
        let takes_self = method.sig.receiver().is_some();
        let params: Vec<Parameter> = method
            .sig
            .inputs
            .iter()
            .filter_map(|arg| match arg {
                FnArg::Typed(arg) => Some(Parameter {
                    name: match &*arg.pat {
                        Pat::Ident(ident) => ident.ident.to_string(),
                        other => tidy(other),
                    },
                    ty: tidy(&arg.ty),
                }),
                FnArg::Receiver(_) => None,
            })
            .collect();
        if !takes_self {
            for stmt in &method.block.stmts {
                if let Stmt::Expr(Expr::Struct(literal), _) = stmt {
                    for field in &literal.fields {
                        initial.insert(tidy(&field.member), tidy(&field.expr));
                    }
                }
            }
            ty.constructors.push(Constructor {
                name,
                doc: doc(&method.attrs),
                required: params,
            });
            continue;
        }
        let body = tidy(&method.block);
        // An `assert!` in front names fields it does not set.
        let set: String = (method.block.stmts.iter())
            .filter(|stmt| !matches!(stmt, Stmt::Macro(_)))
            .map(tidy)
            .collect();
        let field = set
            .split_once("self.")
            .and_then(|(_, rest)| rest.split(['=', '.']).next())
            .map(str::trim);
        let types: Vec<String> = params.into_iter().map(|p| p.ty).collect();
        let start = field.and_then(|field| initial.get(field));
        ty.properties.push(Property {
            default: default_of(&types, start.map(String::as_str), variants),
            repeats: body.contains(".push(") || body.contains(".extend("),
            slot: types.iter().any(|t| t == "Markup" || t == "impl Render"),
            name,
            doc: doc(&method.attrs),
            types,
        });
    }
}

fn default_of(types: &[String], start: Option<&str>, variants: &[Variants]) -> String {
    let chosen = variants
        .iter()
        .find(|v| types.first() == Some(&v.name))
        .and_then(|v| v.values.iter().find(|v| v.default));
    if let Some(chosen) = chosen {
        return chosen.name.clone();
    }
    match start {
        Some("None") => "none".to_owned(),
        Some("Vec::new()" | "Markup::default()" | "\"\"") => "empty".to_owned(),
        Some(value) if !value.contains(':') && !value.contains('(') => value.to_owned(),
        _ => match types.first().map(String::as_str) {
            None | Some("bool") => "false".to_owned(),
            _ => "none".to_owned(),
        },
    }
}

/// Source text for a syntax tree without the spaces between its tokens, and without
/// lifetimes.
fn tidy(node: &impl ToTokens) -> String {
    let mut text = node.to_token_stream().to_string();
    for (from, to) in [
        (" < 'a >", ""),
        (" < '_ >", ""),
        ("'a ", ""),
        ("'_ ", ""),
        (" :: ", "::"),
        (" . ", "."),
        (" < ", "<"),
        ("< ", "<"),
        (" >", ">"),
        ("& ", "&"),
        (" (", "("),
        ("( ", "("),
        (" )", ")"),
        (" ,", ","),
        (" ;", ";"),
    ] {
        text = text.replace(from, to);
    }
    text
}

fn type_name(ty: &SynType) -> String {
    match ty {
        SynType::Path(path) => path
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// The doc comment of an item, one line per `///` line.
fn doc(attrs: &[Attribute]) -> String {
    let lines: Vec<String> = attrs
        .iter()
        .filter(|a| a.path().is_ident("doc"))
        .filter_map(|a| match &a.meta {
            syn::Meta::NameValue(meta) => match &meta.value {
                Expr::Lit(lit) => match &lit.lit {
                    syn::Lit::Str(text) => {
                        let text = text.value();
                        Some(text.strip_prefix(' ').unwrap_or(&text).to_owned())
                    }
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect();
    lines.join("\n").trim().to_owned()
}

#[derive(Default)]
struct Docs {
    purpose: String,
    use_when: Vec<String>,
    use_instead: Vec<String>,
    accessibility: Vec<String>,
    examples: Vec<String>,
}

impl Docs {
    fn read(text: &str) -> Self {
        let mut docs = Self::default();
        let mut lines = text.lines();
        let first: Vec<&str> = lines.by_ref().take_while(|l| !l.is_empty()).collect();
        docs.purpose = plain(&first.join(" "));
        let mut heading = "";
        let mut example: Option<String> = None;
        for line in lines {
            if line.starts_with("```") {
                match example.take() {
                    Some(code) => docs.examples.push(code),
                    None => example = Some(String::new()),
                }
            } else if let Some(code) = &mut example {
                code.push_str(line);
                code.push('\n');
            } else if let Some(title) = line.strip_prefix("## ") {
                heading = title;
            } else {
                let list = match heading {
                    "Use when" => &mut docs.use_when,
                    "Use instead" => &mut docs.use_instead,
                    "Accessibility" => &mut docs.accessibility,
                    _ => continue,
                };
                if let Some(item) = line.strip_prefix("- ") {
                    list.push(plain(item));
                } else if let Some(last) = list.last_mut()
                    && !line.trim().is_empty()
                {
                    last.push(' ');
                    last.push_str(&plain(line.trim()));
                }
            }
        }
        docs
    }
}

/// Drops the link targets of rustdoc links: ``[`A`](path::A)`` becomes `` `A` ``.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("](") {
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        out.push_str(&rest[..open].replacen('[', "", 1));
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    // A link whose label is the path has no target.
    out.replace("[`", "`").replace("`]", "`")
}
