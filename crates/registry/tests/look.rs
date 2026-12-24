//! `chadcn look` against a scratch page with one seeded defect of each kind, in a real
//! headless browser.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::path::{Path, PathBuf};

use chadcn_look::{Report, View};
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
<button class="cn-button" disabled>Not now</button>
<button class="cn-button cn-button-primary">Save</button>
"#;

#[test]
fn what_is_done_on_purpose_is_not_a_finding() {
    let root = app("look-clean", CLEAN);
    let report = run(&root, &[390, 1440], None);
    assert!(!report.has_findings(), "{}", report.to_text(false));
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
