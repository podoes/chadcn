//! `chadcn check` over an application: each rule fires on a real mistake, with the line,
//! and stays quiet on the documented way of writing it.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::path::{Path, PathBuf};

use chadcn_registry::{App, Init, check};

fn app(name: &str, page: &str, css: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // It may not exist yet.
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    let mut app = App::init(&root, Init::default()).unwrap();
    app.eject(&["button", "field"], false).unwrap();
    std::fs::write(root.join("src/page.rs"), page).unwrap();
    std::fs::write(root.join("src/page.css"), css).unwrap();
    root
}

const WRONG: &str = r#"
fn page(rows: &[Row]) -> Markup {
    html! {
        button.stack data-on:click="save()" { "Save" }
        button { (icon::TRASH) }
        input type="checkbox" name="agree";
        @for row in rows {
            table { tr { td { (row.name) } } }
        }
        img src="/logo.png";
        a href="/x" { (icon::PLUS) }
        p style="color: #ff0000" { "Red" }
        (IconButton::new(Label(""), icon::X))
        (Button::new("One").variant(Variant::Primary))
        @if true { (Button::new("Two").variant(Variant::Primary)) }
        dialog { "text" }
    }
}
"#;

#[test]
fn each_mistake_is_found_on_its_line() {
    let root = app("check-wrong", WRONG, ".stack { display: grid; }\n");
    let found: Vec<(usize, &str)> = check::run(&root.join("src"))
        .unwrap()
        .iter()
        .map(|f| (f.line, f.rule))
        .collect();
    assert_eq!(
        found,
        [
            (4, "raw-element"),
            (5, "missing-name"),
            (5, "raw-element"),
            (6, "missing-name"),
            (6, "raw-element"),
            (8, "raw-element"),
            (10, "missing-name"),
            (11, "missing-name"),
            (12, "raw-colour"),
            (13, "missing-name"),
            (15, "many-primary"),
            (16, "raw-element"),
        ]
    );
}

#[test]
fn the_right_way_is_quiet() {
    let page = r#"
fn page(key: &str) -> Markup {
    html! {
        // A hand written element that takes the component's classes is allowed.
        button class="cn-button cn-button-primary" type="button" { "Go" }
        label { "Search" input.cn-input type="search"; }
        input type="hidden" name="csrf" value=(key);
        select.cn-input aria-label="Plan" { button { selectedcontent {} } option { "Free" } }
        img src="/a.png" alt="";
        a href="/x" { (icon::PLUS) span.cn-sr { "Add" } }
        @match key { "a" => { p { "A" } } _ => a href="/b" data-x={ "a" (key) } { "B" } }
    }
}

fn confirm() -> Markup {
    let dialog = Dialog::new(id, "Delete?").action(Button::new("Delete").variant(Variant::Primary));
    html! { (dialog) }
}
"#;
    let root = app("check-right", page, "");
    let found = check::run(&root.join("src")).unwrap();
    assert!(found.is_empty(), "{}", check::to_json(&found));
}

#[test]
fn fix_only_replaces_a_colour_that_one_token_has_in_both_modes() {
    let css = ".a { color: #123456; }\n.b { color: #ffffff; }\n";
    let root = app("check-fix", "", css);
    let theme = root.join("src/ui/theme.css");
    let mut text = std::fs::read_to_string(&theme).unwrap();
    text.push_str(":root {\n  --cn-brand: light-dark(#123456, #123456);\n  --cn-paper: light-dark(#ffffff, #000000);\n}\n");
    std::fs::write(&theme, text).unwrap();

    let found = check::run(&root.join("src")).unwrap();
    assert_eq!(check::fix(&found).unwrap(), 1);
    assert_eq!(
        std::fs::read_to_string(root.join("src/page.css")).unwrap(),
        ".a { color: var(--cn-brand); }\n.b { color: #ffffff; }\n"
    );
    let left = check::run(&root.join("src")).unwrap();
    assert_eq!((left.len(), left[0].line), (1, 2));
}
