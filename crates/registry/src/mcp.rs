//! A Model Context Protocol server over stdio: one JSON-RPC message per line.
//!
//! It serves one application, the directory it was started in. Paths it is given must stay
//! inside that directory, and addresses must be `http` or `https`.

use std::fmt::Write as _;
use std::io::{self, BufRead, Write};
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use crate::docs::{self, Length};
use crate::{App, Error, catalog, check, look, search};

/// Protocol versions whose `initialize` and tools are as implemented here.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
/// Enough for an agent to act on; a longer list repeats itself.
const MAX_FINDINGS: usize = 40;

/// Reads requests from `input` until it ends and writes the answers to `output`.
///
/// # Errors
/// If `input` cannot be read or `output` cannot be written.
pub fn serve(root: &Path, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(message) => answer(root, &message),
            Err(error) => Some(failure(&Value::Null, -32700, &error.to_string())),
        };
        if let Some(answer) = answer {
            writeln!(output, "{answer}")?;
            output.flush()?;
        }
    }
    Ok(())
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// The answer to one message; notifications and responses get none.
fn answer(root: &Path, message: &Value) -> Option<Value> {
    let id = message.get("id")?;
    let method = message.get("method")?.as_str()?;
    let params = &message["params"];
    let result = match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            let version = VERSIONS
                .iter()
                .find(|v| **v == asked)
                .unwrap_or(&VERSIONS[0]);
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "chadcn", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "UI components for this maud app. Search before writing \
                                 markup, check after writing it, look at the page last.",
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let (text, failed) = match call(root, name, &params["arguments"]) {
                Ok(text) => (text, false),
                Err(error) => (chain(&error), true),
            };
            json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
        }
        _ => return Some(failure(id, -32601, "unknown method")),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn chain(error: &Error) -> String {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        let _ = write!(message, ": {cause}");
        source = cause.source();
    }
    message
}

fn tool(name: &str, description: &str, properties: &Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required },
    })
}

fn tools() -> Value {
    let text = |description: &str| json!({ "type": "string", "description": description });
    json!([
        tool(
            "search",
            "Find the component for a need, e.g. \"pick one of three options\".",
            &json!({ "need": text("what the page has to do") }),
            &["need"],
        ),
        tool(
            "describe",
            "One component: when to use it, how to build it, properties, examples. Reads \
             the app's own copy when it has one.",
            &json!({ "name": text("component name, e.g. field") }),
            &["name"],
        ),
        tool(
            "tokens",
            "The theme's CSS tokens, for layout styles of your own.",
            &json!({}),
            &[],
        ),
        tool(
            "eject",
            "Copy components into the app to change their source; call sites stay the same. \
             Only needed to change one.",
            &json!({
                "names": { "type": "array", "items": { "type": "string" } },
                "with_users": {
                    "type": "boolean",
                    "description": "also the components that use them",
                },
            }),
            &["names"],
        ),
        tool(
            "check",
            "Find mistakes in the sources: markup a component covers, unknown classes, \
             hand written colours, missing names, two main actions.",
            &json!({ "dir": text("directory in the app; default src") }),
            &[],
        ),
        tool(
            "look",
            "Open a page headless: overflow, overlap, cut text, contrast, small targets, \
             focus order, missing names, console errors, and screenshot paths.",
            &json!({
                "target": text("http(s) URL, .html file in the app, or component name"),
                "html": text("instead of target: an HTML fragment shown with the app's styles"),
                "width": { "type": "integer", "description": "one width; default 390 and 1440" },
                "theme": text("light or dark"),
                "details": { "type": "boolean", "description": "also focus order and tree" },
                "cookie": { "type": "array", "items": { "type": "string" }, "description": "name=value, to sign in" },
            }),
            &[],
        ),
    ])
}

/// `relative` inside `root`, symlinks resolved.
fn inside(root: &Path, relative: &str) -> Result<PathBuf, Error> {
    let io = |path: &Path| {
        let path = path.to_path_buf();
        move |source| Error::Io { path, source }
    };
    let root = root.canonicalize().map_err(io(root))?;
    let joined = root.join(relative);
    let path = joined.canonicalize().map_err(io(&joined))?;
    if path.starts_with(&root) {
        Ok(path)
    } else {
        Err(Error::BadRequest(format!(
            "`{relative}` is outside the app's directory"
        )))
    }
}

/// Whether writing `path` stays under `root`, which is canonical: it has no `..`, and the
/// nearest part of it that exists, symlinks resolved, is inside.
fn stays_inside(root: &Path, path: &Path) -> bool {
    !path.components().any(|c| c == Component::ParentDir)
        && path
            .ancestors()
            .find(|p| p.symlink_metadata().is_ok())
            .and_then(|p| p.canonicalize().ok())
            .is_some_and(|p| p.starts_with(root))
}

fn eject(root: &Path, arguments: &Value) -> Result<String, Error> {
    let names: Vec<&str> = arguments["names"]
        .as_array()
        .and_then(|names| names.iter().map(Value::as_str).collect())
        .filter(|names: &Vec<&str>| !names.is_empty())
        .ok_or_else(|| Error::BadRequest("`names` must be a list of components".to_owned()))?;
    let root = root.canonicalize().map_err(|source| Error::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let mut app = App::open(&root)?;
    if let Some(path) = app.writes().iter().find(|p| !stays_inside(&root, p)) {
        return Err(Error::BadRequest(format!(
            "`{}` is outside the app's directory",
            path.display()
        )));
    }
    let with_users = arguments["with_users"].as_bool().unwrap_or(false);
    Ok(app
        .eject(&names, with_users)?
        .report("call eject again with `with_users`"))
}

fn string<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, Error> {
    arguments[name]
        .as_str()
        .ok_or_else(|| Error::BadRequest(format!("`{name}` must be a string")))
}

fn call(root: &Path, name: &str, arguments: &Value) -> Result<String, Error> {
    let mut out = String::new();
    match name {
        "search" => {
            let all = docs::all(root)?;
            for d in search::search(string(arguments, "need")?, &all)
                .into_iter()
                .take(4)
            {
                let _ = writeln!(
                    out,
                    "{}: {}\n  use when: {}",
                    d.name,
                    d.purpose,
                    d.use_when.join(" ")
                );
            }
            if out.is_empty() {
                let names: Vec<&str> = catalog::COMPONENTS.iter().map(|c| c.name).collect();
                let _ = writeln!(out, "nothing matches; the components: {}", names.join(", "));
            }
        }
        "describe" => {
            let description = docs::find_one(root, string(arguments, "name")?)?;
            docs::component(&mut out, &description, Length::Full);
        }
        "tokens" => {
            let theme = match App::open(root) {
                Ok(app) => app.theme()?,
                Err(Error::NotInitialised(_)) => catalog::theme("neutral")?.to_owned(),
                Err(error) => return Err(error),
            };
            for line in theme.lines().map(str::trim) {
                if line.starts_with("--cn-") {
                    let _ = writeln!(out, "{line}");
                }
            }
        }
        "eject" => out = eject(root, arguments)?,
        "check" => {
            let dir = inside(root, arguments["dir"].as_str().unwrap_or("src"))?;
            let findings = check::run(&dir)?;
            let prefix = inside(root, ".")?;
            for finding in findings.iter().take(MAX_FINDINGS) {
                let mut shown = finding.clone();
                if let Ok(relative) = shown.file.strip_prefix(&prefix) {
                    shown.file = relative.to_path_buf();
                }
                let _ = writeln!(out, "{shown}");
            }
            let _ = match findings.len() {
                0 => writeln!(out, "no findings"),
                n if n > MAX_FINDINGS => writeln!(out, "… {} more", n - MAX_FINDINGS),
                _ => Ok(()),
            };
        }
        "look" => out = look_tool(root, arguments)?,
        _ => return Err(Error::BadRequest(format!("there is no tool `{name}`"))),
    }
    Ok(out)
}

fn look_tool(root: &Path, arguments: &Value) -> Result<String, Error> {
    let shots = std::env::temp_dir().join("chadcn-shots");
    let snippet;
    let target = if let Some(html) = arguments["html"].as_str() {
        let file = shots.join(format!("snippet-{:016x}.html", chadcn::fingerprint(html)));
        let document = look::page_around(root, html)?;
        std::fs::create_dir_all(&shots)
            .and_then(|()| std::fs::write(&file, document))
            .map_err(|source| Error::Io {
                path: file.clone(),
                source,
            })?;
        // Written here, so it may be opened although it is outside the app.
        snippet = format!("file://{}", file.display());
        &snippet
    } else {
        let target = string(arguments, "target")?;
        let web = target.starts_with("http://") || target.starts_with("https://");
        if !web && catalog::component(target).is_err() {
            if target.contains(':') {
                return Err(Error::BadRequest(
                    "only http and https addresses can be opened".to_owned(),
                ));
            }
            inside(root, target)?;
        }
        target
    };
    let mut request = look::Request::new(target);
    request.theme = arguments["theme"].as_str();
    request.out = Some(&shots);
    if let Some(cookies) = arguments.get("cookie") {
        // The messages must not quote what was sent: it is a secret.
        let list = || Error::BadRequest("`cookie` must be a list of name=value".to_owned());
        for cookie in cookies.as_array().ok_or_else(list)? {
            request
                .cookies
                .push(cookie.as_str().ok_or_else(list)?.parse()?);
        }
    }
    if let Some(width) = arguments["width"].as_u64() {
        let width = u32::try_from(width)
            .ok()
            .filter(|w| (100..=4000).contains(w))
            .ok_or_else(|| Error::BadRequest("`width` must be 100 to 4000".to_owned()))?;
        request.widths.push(width);
    }
    let report = look::look(root, &request)?;
    Ok(report.to_text(arguments["details"].as_bool().unwrap_or(false)))
}
