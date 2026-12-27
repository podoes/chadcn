//! `chadcn look` against a scratch page with one seeded defect of each kind, in a real
//! headless browser.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chadcn_look::{Cookie, Report, View};
use chadcn_registry::{App, Init, look};

/// An app with a few components and one HTML fragment to look at.
fn app(name: &str, snippet: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // It may not exist yet.
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    let mut app = App::init(&root, Init::default()).unwrap();
    app.eject(&["button", "field"], false).unwrap();
    std::fs::write(root.join("page.html"), snippet).unwrap();
    root
}

fn run(root: &Path, widths: &[u32], compare: Option<&Path>) -> Report {
    let mut request = look::Request::new("page.html");
    request.widths = widths.to_vec();
    request.compare = compare;
    let out = root.join("shots");
    request.out = Some(&out);
    look::look(root, &request).unwrap()
}

/// `rule selector` for every finding, sorted.
fn found(view: &View) -> Vec<String> {
    let mut found: Vec<String> = view
        .findings
        .iter()
        .map(|f| format!("{} {}", f.rule, f.selector))
        .collect();
    found.sort();
    found
}

const DEFECTS: &str = r##"
<style>
  #wide { width: 500px; height: 10px; }
  #over { position: relative; }
  #second { position: absolute; left: 10px; top: 0; }
  #cut { width: 60px; overflow: hidden; white-space: nowrap; }
  #faint { color: #bbbbbb; }
  #tiny { width: 14px; height: 14px; padding: 0; }
  #flip { display: flex; flex-direction: row-reverse; gap: 8px; justify-content: flex-end; }
  p, div { margin: 0 0 8px; }
</style>
<div id="wide"></div>
<div id="over"><button class="cn-button" id="first">First button</button><button class="cn-button" id="second">Second</button></div>
<p id="cut">This sentence does not fit in its box</p>
<p id="faint">Hard to read</p>
<div><button id="tiny" aria-label="Close"></button></div>
<div id="flip"><button class="cn-button" id="ok">Accept</button><button class="cn-button" id="no">Decline</button></div>
<div data-ui="card"><button class="cn-button" id="silent"><svg width="16" height="16" aria-hidden="true"></svg></button></div>
<div><input class="cn-input" id="unlabelled"></div>
<script>console.error("boom");</script>
"##;

#[test]
fn each_seeded_defect_is_found() {
    let root = app("look-defects", DEFECTS);
    let report = run(&root, &[390], None);
    let view = &report.views[0];
    assert_eq!(
        found(view),
        [
            "clipped-text #cut",
            "console-error window",
            "focus-order #no",
            "horizontal-overflow #wide",
            "low-contrast #faint",
            "missing-name #silent",
            "missing-name #unlabelled",
            "overlap #second",
            "tiny-target #tiny",
        ],
        "{}",
        report.to_text(true)
    );
    let text = report.to_text(true);
    assert!(text.contains("missing-name: #silent (card)"), "{text}");
    assert!(text.contains("ends at x=500 in a 390px window"), "{text}");
    assert!(std::fs::metadata(&view.screenshot).unwrap().len() > 1000);
    assert_eq!(view.focus_order[0], "button \"First button\"");
}

const CLEAN: &str = r#"
<p>Read the <a href="/docs">guide</a> first.</p>
<div class="cn-password">
  <label for="pw">Password</label>
  <input class="cn-input" id="pw" type="password">
</div>
<p><label style="display: inline-block; padding: 4px 0"><input type="checkbox"> Remember me</label></p>
<div style="overflow-x: auto"><div style="width: 900px">A wide table scrolls.</div></div>
<span style="position: absolute; width: 1px; height: 1px; overflow: hidden">For screen readers only</span>
<style>.enters { transition: opacity 400ms; } @starting-style { .enters { opacity: 0; } }</style>
<p class="enters">Fades in when the page loads</p>
<nav style="height: 70px; margin-bottom: 120px; overflow-y: auto">
  <a href="/1" style="display: block; height: 30px">One</a><a href="/2" style="display: block; height: 30px">Two</a>
  <a href="/3" style="display: block; height: 30px">Three</a><a href="/4" style="display: block; height: 30px">Four</a>
  <a href="/5" style="display: block; height: 30px">Five</a><a href="/6" style="display: block; height: 30px">Six</a>
</nav>
<button class="cn-button" disabled>Not now</button>
<button class="cn-button cn-button-primary">Save</button>
"#;

#[test]
fn what_is_done_on_purpose_is_not_a_finding() {
    let root = app("look-clean", CLEAN);
    let report = run(&root, &[390, 1440], None);
    assert!(!report.has_findings(), "{}", report.to_text(false));
}

type Requests = Vec<(String, String)>;

/// A server that shows its page only with the cookie, and keeps the `Host` and `Cookie`
/// of every request. The page also asks another host, by the same server's other name.
fn signed_in_only() -> (u16, Arc<Mutex<Requests>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let log = Arc::clone(&log);
            std::thread::spawn(move || {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let (mut host, mut cookie) = (String::new(), String::new());
                while let Some(Ok(line)) = lines.next() {
                    if line.is_empty() {
                        break;
                    }
                    if let Some(value) = line.strip_prefix("Host: ") {
                        value.clone_into(&mut host);
                    } else if let Some(value) = line.strip_prefix("Cookie: ") {
                        value.clone_into(&mut cookie);
                    }
                }
                if host.is_empty() {
                    return;
                }
                let said = if cookie.contains("session=s3cret") {
                    "Signed in"
                } else {
                    "Sign in"
                };
                log.lock().unwrap().push((host, cookie));
                let body = format!(
                    "<!doctype html><html lang=\"en\"><title>t</title><main><h1>{said}</h1>\
                     <img alt=\"\" src=\"http://localhost:{port}/pixel\"></main>\
                     <script>if (document.cookie) console.error(document.cookie)</script>"
                );
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{body}",
                    body.len()
                );
            });
        }
    });
    (port, seen)
}

#[test]
fn a_cookie_reaches_its_host_only_and_is_never_told() {
    let (port, seen) = signed_in_only();
    let url = format!("http://127.0.0.1:{port}/");
    let root = app("look-cookie", "");
    let mut request = look::Request::new(&url);
    request.widths = vec![390];
    let out = root.join("shots");
    request.out = Some(&out);
    request.cookies = vec!["session=s3cret".parse::<Cookie>().unwrap()];
    let report = look::look(&root, &request).unwrap();

    let seen = seen.lock().unwrap();
    let cookies_of = |name: &str| -> Vec<&str> {
        seen.iter()
            .filter(|(host, _)| host.starts_with(name))
            .map(|(_, cookie)| cookie.as_str())
            .collect()
    };
    assert_eq!(cookies_of("127.0.0.1").first(), Some(&"session=s3cret"));
    let elsewhere = cookies_of("localhost");
    assert!(!elsewhere.is_empty() && elsewhere.iter().all(|c| c.is_empty()));

    let told = format!(
        "{}{}{request:?}",
        report.to_text(true),
        serde_json::to_string(&report).unwrap()
    );
    assert!(told.contains("Signed in"), "{told}");
    assert!(!told.contains("s3cret"), "{told}");
    let refused = "s3cret".parse::<Cookie>().unwrap_err().to_string();
    assert!(!refused.contains("s3cret"), "{refused}");
}

#[test]
fn a_change_is_located_against_an_earlier_screenshot() {
    let root = app(
        "look-compare",
        "<p>Same</p><button class=\"cn-button\">Before</button>",
    );
    let earlier = run(&root, &[390], None).views[0].screenshot.clone();
    let reference = root.join("before.png");
    std::fs::copy(earlier, &reference).unwrap();

    let same = run(&root, &[], Some(&reference));
    let difference = same.views[0].difference.as_ref().unwrap();
    assert_eq!((same.views[0].width, difference.percent), (390, 0.0));

    std::fs::write(
        root.join("page.html"),
        "<p>Same</p><button class=\"cn-button cn-button-primary\">After</button>",
    )
    .unwrap();
    let changed = run(&root, &[], Some(&reference));
    let difference = changed.views[0].difference.as_ref().unwrap();
    assert!(difference.percent > 0.0);
    assert_eq!(
        difference.regions[0].selector.as_deref(),
        Some("button.cn-button"),
        "{}",
        changed.to_text(false)
    );
    assert!(difference.picture.is_file());
}
