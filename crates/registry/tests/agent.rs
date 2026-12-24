//! What an agent uses: the MCP server spoken to over its pipes, and the short docs.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use chadcn_registry::{App, Init, docs};
use serde_json::{Value, json};

fn app(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // It may not exist yet.
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    App::init(&root, Init::default()).unwrap();
    root
}

struct Client {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    id: u64,
}

impl Client {
    fn start(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_chadcn"))
            .arg("mcp")
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            input,
            output,
            id: 0,
        }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input, "{message}").unwrap();
    }

    fn request(&mut self, method: &str, params: &Value) -> Value {
        self.id += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": self.id, "method": method, "params": params }));
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        let answer: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(answer["id"], self.id, "{line}");
        answer
    }

    /// The text of a tool's answer and whether it failed.
    fn call(&mut self, tool: &str, arguments: &Value) -> (String, bool) {
        let answer = self.request(
            "tools/call",
            &json!({ "name": tool, "arguments": arguments }),
        );
        let result = &answer["result"];
        (
            result["content"][0]["text"].as_str().unwrap().to_owned(),
            result["isError"].as_bool().unwrap(),
        )
    }
}

#[test]
fn a_client_can_initialise_and_use_every_tool() {
    let root = app("mcp");
    std::fs::write(
        root.join("src/page.rs"),
        "fn p() { html! { button { \"x\" } } }",
    )
    .unwrap();
    let mut client = Client::start(&root);
    let hello = client.request(
        "initialize",
        &json!({ "protocolVersion": "2025-06-18", "capabilities": {},
                 "clientInfo": { "name": "test", "version": "1" } }),
    );
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    // A notification gets no answer: the next line read answers the next request.
    client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let tools = client.request("tools/list", &json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["search", "describe", "tokens", "eject", "check", "look"]
    );
    // The list is in every conversation's context.
    assert!(
        tools.to_string().len() < 2500,
        "{}",
        tools.to_string().len()
    );

    let (found, _) = client.call("search", &json!({ "need": "pick one of three options" }));
    assert!(found.starts_with("choice:"), "{found}");

    let (described, _) = client.call("describe", &json!({ "name": "button" }));
    assert!(
        described.contains("Button::new(label: &str)"),
        "{described}"
    );
    let (tokens, _) = client.call("tokens", &json!({}));
    assert!(tokens.contains("--cn-action:"), "{tokens}");

    let (checked, _) = client.call("check", &json!({}));
    assert!(
        checked.starts_with("src/page.rs:1: raw-element:"),
        "{checked}"
    );

    let (seen, failed) = client.call(
        "look",
        &json!({ "html": "<p style=\"color:#ccc\">faint</p>", "width": 390 }),
    );
    assert!(!failed && seen.contains("low-contrast"), "{seen}");

    for (tool, arguments) in [
        ("check", json!({ "dir": ".." })),
        ("check", json!({ "dir": "/etc" })),
        (
            "look",
            json!({ "target": "../mcp/src/page.rs/../../../Cargo.toml" }),
        ),
        ("look", json!({ "target": "file:///etc/hostname" })),
    ] {
        let (message, failed) = client.call(tool, &arguments);
        assert!(failed, "{tool} {arguments}: {message}");
    }
    let unknown = client.request("resources/list", &json!({}));
    assert_eq!(unknown["error"]["code"], -32601);

    drop(client.input);
    assert!(client.child.wait().unwrap().success());
}

#[test]
fn eject_writes_only_inside_the_app() {
    let root = app("mcp-eject");
    let outside = app("mcp-eject-outside");
    let mut client = Client::start(&root);
    let (done, failed) = client.call("eject", &json!({ "names": ["button"] }));
    assert!(!failed && done.contains("ejected button"), "{done}");
    assert!(done.contains("with_users"), "{done}");
    assert!(root.join("src/ui/button/button.rs").is_file());

    // A component folder that is a link to somewhere else.
    std::os::unix::fs::symlink(&outside, root.join("src/ui/badge")).unwrap();
    let (message, failed) = client.call("eject", &json!({ "names": ["badge"] }));
    assert!(failed && message.contains("outside"), "{message}");
    assert!(!outside.join("badge.rs").exists());
    std::fs::remove_file(root.join("src/ui/badge")).unwrap();

    // A components directory outside, also behind a directory that does not exist yet.
    let config = std::fs::read_to_string(root.join("chadcn.json")).unwrap();
    for dir in [
        "../mcp-eject-outside/ui",
        "nowhere/../../mcp-eject-outside/ui",
    ] {
        std::fs::write(
            root.join("chadcn.json"),
            config.replace("\"src/ui\"", &format!("\"{dir}\"")),
        )
        .unwrap();
        let (message, failed) = client.call("eject", &json!({ "names": ["card"] }));
        assert!(failed && message.contains("outside"), "{dir}: {message}");
        assert!(!outside.join("ui").exists(), "{dir}");
    }
}

#[test]
fn the_short_docs_show_the_apps_own_changes() {
    let root = app("llm-docs");
    let mut installed = App::open(&root).unwrap();
    installed.eject(&["badge"], false).unwrap();
    let file = root.join("src/ui/badge/badge.rs");
    let source = std::fs::read_to_string(&file).unwrap();
    let changed = source.replacen(
        "impl Attributes for",
        "impl<'a> Badge<'a> {\n    /// Ours.\n    pub fn blinking(self) -> Self {\n        self\n    }\n}\n\nimpl Attributes for",
        1,
    );
    assert_ne!(source, changed);
    std::fs::write(&file, changed).unwrap();

    let text = docs::for_llm(&root).unwrap();
    assert!(text.contains(".blinking()"), "{text}");
    assert!(text.contains("## badge:"), "{text}");
    // What stayed in the library is there too.
    assert!(text.contains("## table:"), "{text}");
}
