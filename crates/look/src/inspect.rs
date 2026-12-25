//! One look: load the page at each width, collect findings, focus order, the
//! accessibility tree and a screenshot.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::report::{Difference, Finding, Region, Report, View};
use crate::{Cookie, Error, Key, Page, base64};

const AUDIT: &str = include_str!("audit.js");
const COMPARE: &str = include_str!("compare.js");
/// Tallest screenshot taken.
const MAX_HEIGHT: u32 = 8000;
/// More stops than this are not worth listing.
const MAX_STOPS: usize = 60;
const MAX_TREE: usize = 80;

/// A side of a theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Scheme {
    /// Light.
    Light,
    /// Dark.
    Dark,
}

impl Scheme {
    /// `light` or `dark`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// How to look.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Options {
    /// Window widths; below 600 the window behaves as a phone.
    pub widths: Vec<u32>,
    /// Forces the light or the dark side.
    pub scheme: Option<Scheme>,
    /// Where screenshots go.
    pub out: PathBuf,
    /// A PNG to compare each screenshot with.
    pub reference: Option<PathBuf>,
    /// Sent to the host of the address, for a page behind a sign-in.
    pub cookies: Vec<Cookie>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            widths: vec![390, 1440],
            scheme: None,
            out: std::env::temp_dir().join("chadcn-shots"),
            reference: None,
            cookies: Vec::new(),
        }
    }
}

/// The width of a PNG, from its header.
///
/// # Errors
/// If the file cannot be read or is not a PNG.
pub fn png_width(path: &Path) -> Result<u32, Error> {
    let bytes = read(path)?;
    match bytes.get(..20) {
        Some([0x89, b'P', b'N', b'G', .., a, b, c, d]) => Ok(u32::from_be_bytes([*a, *b, *c, *d])),
        _ => Err(Error::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::InvalidData, "not a PNG"),
        }),
    }
}

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    std::fs::read(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    std::fs::write(path, bytes).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// A file name for an address: the letters and digits of its path and query, or of the
/// last parts of a long one.
fn slug(url: &str) -> String {
    let after = url.split_once("://").map_or(url, |(_, rest)| rest);
    let path = after.split_once('/').map_or(after, |(_, path)| path);
    let words: Vec<&str> = path
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty() && *w != "html")
        .collect();
    let tail = words[words.len().saturating_sub(10)..].join("-");
    if tail.is_empty() {
        "page".to_owned()
    } else {
        tail
    }
}

/// Opens `url` in `page` at every width of `options` and reports what it finds.
///
/// # Errors
/// If the page cannot be loaded, the browser fails, or a file cannot be read or written.
pub fn inspect(page: &mut Page, url: &str, options: &Options) -> Result<Report, Error> {
    std::fs::create_dir_all(&options.out).map_err(|source| Error::Io {
        path: options.out.clone(),
        source,
    })?;
    // Read before anything is written: it may be the screenshot of an earlier run.
    let reference = options.reference.as_deref().map(read).transpose()?;
    for cookie in &options.cookies {
        page.set_cookie(url, cookie)?;
    }
    let name = slug(url);
    let mut views = Vec::with_capacity(options.widths.len());
    for &width in &options.widths {
        let height = if width < 600 { 844 } else { 900 };
        let scheme = options.scheme.map(Scheme::name);
        page.viewport(width, height, scheme)?;
        page.goto(url)?;
        if let Some(scheme) = scheme {
            page.eval(&format!(
                "document.documentElement.classList.remove('light', 'dark'), \
                 document.documentElement.classList.add('{scheme}')"
            ))?;
            page.settle()?;
        }
        page.eval(AUDIT)?;
        let mut findings: Vec<Finding> =
            serde_findings(&page.eval(&format!("window.__look.audit({width})"))?);

        let page_height = page
            .eval("document.documentElement.scrollHeight")?
            .as_u64()
            .and_then(|h| u32::try_from(h).ok())
            .unwrap_or(height)
            .clamp(1, MAX_HEIGHT);
        let screenshot = options.out.join(format!("{name}-{width}.png"));
        let png = page.screenshot(width, page_height)?;
        write(&screenshot, &png)?;
        let difference = match &reference {
            Some(reference) => Some(compare(
                page,
                &png,
                reference,
                &options.out.join(format!("{name}-{width}-diff.png")),
            )?),
            None => None,
        };

        let tree = tree(page, &mut findings)?;
        let focus_order = focus(page, &mut findings)?;
        findings.extend(page.console_errors().into_iter().map(|error| Finding {
            rule: "console-error".to_owned(),
            selector: "window".to_owned(),
            component: None,
            problem: error,
            fix: "open the page's console; fix the script or the missing file".to_owned(),
        }));
        views.push(View {
            width,
            height,
            findings,
            screenshot,
            difference,
            focus_order,
            tree,
        });
    }
    Ok(Report {
        url: url.to_owned(),
        views,
    })
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn finding(rule: &str, at: &Value, problem: String, fix: &str) -> Finding {
    Finding {
        rule: rule.to_owned(),
        selector: text(&at["selector"]),
        component: at["component"].as_str().map(str::to_owned),
        problem,
        fix: fix.to_owned(),
    }
}

fn serde_findings(list: &Value) -> Vec<Finding> {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|f| finding(&text(&f["rule"]), f, text(&f["problem"]), &text(&f["fix"])))
        .collect()
}

fn compare(
    page: &mut Page,
    shot: &[u8],
    reference: &[u8],
    picture: &Path,
) -> Result<Difference, Error> {
    let mut result = page.eval(&format!(
        "({COMPARE})('{}', '{}')",
        base64::encode(shot),
        base64::encode(reference)
    ))?;
    let image = result["picture"]
        .as_str()
        .and_then(base64::decode)
        .unwrap_or_default();
    write(picture, &image)?;
    let size = |v: &Value| {
        [0, 1].map(|i| {
            v[i].as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or_default()
        })
    };
    let regions: Vec<Region> = serde_json::from_value(result["regions"].take())
        .map_err(|e| Error::Script(e.to_string()))?;
    Ok(Difference {
        percent: result["percent"].as_f64().unwrap_or_default(),
        size: size(&result["size"]),
        reference_size: size(&result["reference_size"]),
        regions,
        picture: picture.to_path_buf(),
    })
}

/// Backend node id to the `data-ui` around that node.
fn components(node: &Value, around: Option<&str>, out: &mut HashMap<u64, String>) {
    let attributes = node["attributes"].as_array().map(Vec::as_slice);
    let own = attributes.and_then(|list| {
        list.as_chunks::<2>()
            .0
            .iter()
            .find(|pair| pair[0] == "data-ui")
            .and_then(|pair| pair[1].as_str())
    });
    let around = own.or(around);
    if let (Some(id), Some(component)) = (node["backendNodeId"].as_u64(), around) {
        out.insert(id, component.to_owned());
    }
    for key in ["children", "shadowRoots"] {
        for child in node[key].as_array().into_iter().flatten() {
            components(child, around, out);
        }
    }
}

/// Roles that must have a name, or a person cannot tell what they are.
const NAMED: [&str; 16] = [
    "button",
    "link",
    "textbox",
    "searchbox",
    "combobox",
    "listbox",
    "checkbox",
    "radio",
    "switch",
    "slider",
    "spinbutton",
    "tab",
    "menuitem",
    "dialog",
    "alertdialog",
    "image",
];

/// Roles that say nothing about the structure of a page.
const PLAIN: [&str; 8] = [
    "generic",
    "none",
    "StaticText",
    "InlineTextBox",
    "LineBreak",
    "RootWebArea",
    "LabelText",
    "MenuListPopup",
];

/// The accessibility tree as lines, and a finding for each node that lacks a name.
fn tree(page: &mut Page, findings: &mut Vec<Finding>) -> Result<Vec<String>, Error> {
    let document = page.call("DOM.getDocument", &json!({ "depth": -1, "pierce": true }))?;
    let mut component_of = HashMap::new();
    components(&document["root"], None, &mut component_of);
    let answer = page.call("Accessibility.getFullAXTree", &json!({}))?;
    let nodes = answer["nodes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let by_id: HashMap<&str, &Value> = nodes
        .iter()
        .filter_map(|n| Some((n["nodeId"].as_str()?, n)))
        .collect();

    let mut lines = Vec::new();
    let mut unnamed = Vec::new();
    let mut more = 0_usize;
    // Node, depth of the line above it, component of the line above it.
    let mut pending: Vec<(&Value, usize, Option<&str>)> = nodes
        .first()
        .map(|root| (root, 0, None))
        .into_iter()
        .collect();
    while let Some((node, mut depth, mut inside)) = pending.pop() {
        let role = node["role"]["value"].as_str().unwrap_or_default();
        let name = node["name"]["value"].as_str().unwrap_or_default().trim();
        let backend = node["backendDOMNodeId"].as_u64();
        if node["ignored"] != true && !role.is_empty() && !PLAIN.contains(&role) {
            let component = backend
                .and_then(|id| component_of.get(&id))
                .map(String::as_str);
            if lines.len() < MAX_TREE {
                let mut line = format!("{}{role}", "  ".repeat(depth));
                if !name.is_empty() {
                    line.push_str(&format!(
                        " \"{}\"",
                        name.chars().take(60).collect::<String>()
                    ));
                }
                if let Some(value) = node["value"]["value"].as_str().filter(|v| !v.is_empty()) {
                    line.push_str(&format!(
                        " = \"{}\"",
                        value.chars().take(40).collect::<String>()
                    ));
                }
                if let Some(component) = component.filter(|c| Some(*c) != inside) {
                    line.push_str(&format!(" [{component}]"));
                }
                lines.push(line);
            } else {
                more += 1;
            }
            if name.is_empty()
                && NAMED.contains(&role)
                && let Some(backend) = backend
            {
                unnamed.push((role.to_owned(), backend));
            }
            depth += 1;
            inside = component.or(inside);
        }
        for child in node["childIds"].as_array().into_iter().flatten().rev() {
            if let Some(child) = child.as_str().and_then(|id| by_id.get(id)) {
                pending.push((child, depth, inside));
            }
        }
    }
    if more > 0 {
        lines.push(format!("… {more} more nodes"));
    }

    for (role, backend) in unnamed {
        let node = page.call("DOM.resolveNode", &json!({ "backendNodeId": backend }))?;
        let at = page.call(
            "Runtime.callFunctionOn",
            &json!({
                "objectId": node["object"]["objectId"],
                "functionDeclaration":
                    "function () { return { ...window.__look.where(this), tag: this.localName }; }",
                "returnByValue": true,
            }),
        )?;
        let at = &at["result"]["value"];
        // An `svg` without `aria-hidden` is an image to the tree but decoration to a person.
        if role == "image" && at["tag"] != "img" {
            continue;
        }
        let fix = match role.as_str() {
            "image" => "add alt text, or alt=\"\" if it is decoration",
            "dialog" | "alertdialog" => "point aria-labelledby at its title (`Dialog` does)",
            "button" | "link" | "tab" | "menuitem" => {
                "add visible text or aria-label (`IconButton` requires a `Label`)"
            }
            _ => "tie a `label` to it (`Input` and the other fields require a `Label`)",
        };
        findings.push(finding(
            "missing-name",
            at,
            format!("a {role} without an accessible name"),
            fix,
        ));
    }
    Ok(lines)
}

/// What `Tab` reaches, and a finding where that order is not the order on screen.
fn focus(page: &mut Page, findings: &mut Vec<Finding>) -> Result<Vec<String>, Error> {
    page.eval("document.activeElement?.blur()")?;
    let mut order = Vec::new();
    // Where in `order` the page's start is: `Tab` carries on from whatever had the focus.
    let mut start = 0;
    let mut outside = 0;
    while order.len() < MAX_STOPS && outside < 2 {
        page.press(Key::Tab)?;
        let stop = page.eval("window.__look.focused()")?;
        if stop.is_null() {
            break;
        }
        if stop == "out" {
            start = order.len();
            outside += 1;
            continue;
        }
        let mut line = text(&stop["name"]);
        if let Some(component) = stop["component"].as_str() {
            line.push_str(&format!(" [{component}]"));
        }
        order.push(line);
        if let Some(problem) = stop["problem"].as_str() {
            findings.push(finding(
                "focus-order",
                &stop,
                problem.to_owned(),
                "order the source as it reads and drop tabindex and reversed flex or grid order",
            ));
        }
    }
    order.rotate_left(start);
    Ok(order)
}

#[cfg(test)]
mod test {
    use super::slug;

    #[test]
    fn names_tell_gallery_states_apart() {
        assert_eq!(
            slug("http://127.0.0.1:4600/c/button?state=sizes&theme=warm-dark"),
            "c-button-state-sizes-theme-warm-dark"
        );
        assert_eq!(slug("file:///tmp/a%20b/page.html"), "tmp-a-20b-page");
        assert_eq!(slug("http://localhost/"), "page");
    }
}
