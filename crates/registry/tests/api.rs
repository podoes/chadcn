//! The registry and the install path, through the public API.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::path::{Path, PathBuf};
use std::process::Command;

use chadcn_registry::{App, ChangeKind, Error, Init, catalog, check, describe, describe_all};

/// A fresh directory for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // It may not exist yet.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("the test directory is writable");
    dir
}

#[test]
fn every_component_is_fully_described() {
    let all = describe_all().unwrap();
    assert_eq!(all.len(), catalog::COMPONENTS.len());
    let button = describe("button").unwrap();
    let ty = &button.types[0];
    assert_eq!(ty.name, "Button");
    assert!(ty.attributes);
    let new = &ty.constructors[0];
    assert_eq!(
        (new.name.as_str(), new.required[0].ty.as_str()),
        ("new", "&str")
    );
    let default = |name: &str| {
        let p = ty.properties.iter().find(|p| p.name == name).unwrap();
        p.default.clone()
    };
    assert_eq!(default("variant"), "Secondary");
    assert_eq!(default("size"), "Medium");
    assert_eq!(default("loading"), "false");
    assert_eq!(default("icon"), "none");
    let area = describe("field").unwrap();
    let area = area.types.iter().find(|t| t.name == "TextArea").unwrap();
    assert_eq!(
        area.properties
            .iter()
            .find(|p| p.name == "rows")
            .unwrap()
            .default,
        "4"
    );
    let table = describe("table").unwrap();
    let row = table.types[1]
        .properties
        .iter()
        .find(|p| p.name == "row")
        .unwrap();
    assert!(row.repeats);
}

#[test]
fn dependencies_follow_from_imports_and_classes() {
    let of = |name| catalog::component(name).unwrap().dependencies();
    assert_eq!(of("menu"), ["button", "icon"]);
    assert_eq!(of("dialog"), ["button", "icon"]);
    assert_eq!(of("choice"), ["field"]);
    assert_eq!(of("empty-state"), ["icon"]);
    assert!(of("table").is_empty());
}

#[test]
fn everything_installs_and_passes_the_check() {
    let root = scratch("all");
    let mut app = App::init(&root, Init::default()).unwrap();
    let names: Vec<&str> = catalog::COMPONENTS.iter().map(|c| c.name).collect();
    assert_eq!(app.add(&names).unwrap().len(), names.len());
    let findings = check::run(&root.join("src")).unwrap();
    assert!(findings.is_empty(), "{}", check::to_json(&findings));
    assert!(app.diff().unwrap().is_empty());
    let module = std::fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(
        module.contains("include_str!(\"theme.css\"),\n    include_str!(\"base.css\")"),
        "{module}"
    );
    let button = std::fs::read_to_string(root.join("src/ui/button.rs")).unwrap();
    assert!(
        button.contains("//! ```ignore\n//! use chadcn::Attributes;\n//! use crate::ui::button"),
        "{button}"
    );
}

#[test]
fn an_edited_copy_is_reported_and_an_update_merges_into_it() {
    let root = scratch("update");
    let mut app = App::init(&root, Init::default()).unwrap();
    assert_eq!(app.add(&["badge"]).unwrap(), ["badge"]);
    let css = root.join("src/ui/badge.css");
    let original = std::fs::read_to_string(&css).unwrap();

    // Pretend the app was installed from an older registry: the base and its hash lack
    // the last line, which the registry "adds" now. The app edited the first line.
    let lines: Vec<&str> = original.lines().collect();
    let older = lines[..lines.len() - 1].join("\n") + "\n";
    let config_path = root.join("chadcn.json");
    let config = std::fs::read_to_string(&config_path).unwrap();
    let hash = |text: &str| format!("{:016x}", chadcn::fingerprint(text));
    std::fs::write(
        &config_path,
        config.replace(&hash(&original), &hash(&older)),
    )
    .unwrap();
    std::fs::write(root.join(".chadcn/base/badge.css"), &older).unwrap();
    std::fs::write(&css, format!("/* mine */\n{older}")).unwrap();

    let mut app = App::open(&root).unwrap();
    let changes = app.diff().unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].kind, ChangeKind::Diverged);
    assert!(
        changes[0].diff.contains("+/* mine */"),
        "{}",
        changes[0].diff
    );

    let changes = app.update().unwrap();
    assert_eq!(changes[0].kind, ChangeKind::Updated);
    assert_eq!(
        std::fs::read_to_string(&css).unwrap(),
        format!("/* mine */\n{original}")
    );
    assert_eq!(app.diff().unwrap()[0].kind, ChangeKind::Edited);
}

#[test]
fn mistakes_are_refused_with_the_way_out() {
    let root = scratch("refuse");
    let message = |e: Error| e.to_string();
    assert!(message(App::open(&root).unwrap_err()).contains("chadcn init"));
    let mut app = App::init(&root, Init::default()).unwrap();
    assert!(message(app.add(&["buttn-typo"]).unwrap_err()).contains("chadcn list"));
    std::fs::write(root.join("src/ui/badge.rs"), "mine").unwrap();
    assert!(matches!(app.add(&["badge"]), Err(Error::Occupied(_))));
    assert!(matches!(
        App::init(&root, Init::default()),
        Err(Error::AlreadyInitialised(_))
    ));
}

/// The copy-in path: an app outside the workspace, set up with the command, compiles and
/// passes its own class check without a warning.
#[test]
fn an_app_built_with_the_command_compiles() {
    let root = scratch("example-app");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"example-app\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
             [dependencies]\nchadcn = {{ path = {:?} }}\nmaud = \"0.27.0\"\n\n[workspace]\n",
            workspace.join("crates/chadcn")
        ),
    )
    .unwrap();
    // The same versions as the workspace, so nothing is downloaded.
    std::fs::copy(workspace.join("Cargo.lock"), root.join("Cargo.lock")).unwrap();
    std::fs::write(
        root.join("src/main.rs"),
        r#"//! An app that owns its components.
mod ui;

use chadcn::{Attributes, Label};
use maud::{Render, html};

fn main() {
    let page = html! {
        style { (maud::PreEscaped(ui::CSS)) }
        (ui::field::Input::new(Label("Email"), "email").flag("data-bind:email"))
        (ui::button::Button::new("Save").variant(ui::button::Variant::Primary).submit())
        script { (maud::PreEscaped(ui::JS)) }
    };
    assert!(page.render().into_string().contains("data-ui=\"input\""));
}
"#,
    )
    .unwrap();
    for args in [&["init"][..], &["add", "button", "field"]] {
        let status = Command::new(env!("CARGO_BIN_EXE_chadcn"))
            .args(args)
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success(), "chadcn {args:?}");
    }
    for command in [&["run"][..], &["test"]] {
        let output = Command::new(env!("CARGO"))
            .args(command)
            .args(["--offline", "--quiet"])
            .env("RUSTFLAGS", "-D warnings")
            .env("CARGO_TARGET_DIR", workspace.join("target/example-app"))
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "cargo {command:?}:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn hash(text: &str) -> String {
    format!("{:016x}", chadcn::fingerprint(text))
}

fn config(root: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(root.join("chadcn.json")).unwrap()).unwrap()
}

fn set_config(root: &Path, config: &serde_json::Value) {
    std::fs::write(root.join("chadcn.json"), config.to_string()).unwrap();
}

#[test]
fn update_brings_the_files_and_dependencies_a_component_gained() {
    let root = scratch("gained");
    let mut app = App::init(&root, Init::default()).unwrap();
    app.add(&["menu"]).unwrap();
    // As installed from a registry where `menu` had no script and did not use `icon`.
    let mut older = config(&root);
    let components = older["components"].as_object_mut().unwrap();
    components.remove("icon");
    components["menu"]
        .as_object_mut()
        .unwrap()
        .remove("menu.js");
    set_config(&root, &older);
    for file in ["menu.js", "icon.rs", "icon.css"] {
        std::fs::remove_file(root.join("src/ui").join(file)).unwrap();
        std::fs::remove_file(root.join(".chadcn/base").join(file)).unwrap();
    }

    let mut app = App::open(&root).unwrap();
    assert_eq!(app.diff().unwrap().len(), 3);
    let changes = app.update().unwrap();
    assert!(changes.iter().all(|c| c.kind == ChangeKind::Added));
    for file in ["menu.js", "icon.rs", "icon.css"] {
        assert!(root.join("src/ui").join(file).exists(), "{file}");
    }
    let module = std::fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(module.contains("pub mod icon;"), "{module}");
    assert!(module.contains("include_str!(\"menu.js\")"), "{module}");
    assert!(app.diff().unwrap().is_empty());
}

#[test]
fn a_file_the_registry_dropped_is_removed_unless_it_was_edited() {
    let root = scratch("dropped");
    let mut app = App::init(&root, Init::default()).unwrap();
    app.add(&["badge", "card"]).unwrap();
    // Both components "had" a script once; the app edited the one of `card`.
    let mut older = config(&root);
    for (component, installed, local) in [("badge", "a()", "a()"), ("card", "b()", "mine()")] {
        older["components"][component][format!("{component}.js")] = hash(installed).into();
        std::fs::write(root.join(format!("src/ui/{component}.js")), local).unwrap();
        std::fs::write(root.join(format!(".chadcn/base/{component}.js")), installed).unwrap();
    }
    // A whole component the registry no longer has stays as it is.
    older["components"]["gizmo"] = serde_json::json!({ "gizmo.rs": hash("g") });
    std::fs::write(root.join("src/ui/gizmo.rs"), "g").unwrap();
    set_config(&root, &older);

    let mut app = App::open(&root).unwrap();
    let kinds: Vec<(String, ChangeKind)> = app
        .update()
        .unwrap()
        .into_iter()
        .map(|c| {
            (
                c.file.file_name().unwrap().to_string_lossy().into_owned(),
                c.kind,
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("badge.js".to_owned(), ChangeKind::Dropped),
            ("card.js".to_owned(), ChangeKind::Detached),
            ("gizmo.rs".to_owned(), ChangeKind::Retired),
        ]
    );
    assert!(!root.join("src/ui/badge.js").exists());
    assert_eq!(
        std::fs::read_to_string(root.join("src/ui/card.js")).unwrap(),
        "mine()"
    );
    let module = std::fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(
        !module.contains("badge.js") && !module.contains("card.js"),
        "{module}"
    );
    assert!(module.contains("pub mod gizmo;"), "{module}");
}

#[test]
fn a_merge_that_fails_changes_nothing() {
    let root = scratch("merge-fails");
    let mut app = App::init(&root, Init::default()).unwrap();
    app.add(&["badge", "card"]).unwrap();
    // Both stylesheets are outdated. `badge.css` was not edited, `card.css` was made
    // into something `git merge-file` refuses.
    let mut older = config(&root);
    for (component, local) in [("badge", "old"), ("card", "binary\0")] {
        let file = format!("{component}.css");
        older["components"][component][&file] = hash("old").into();
        std::fs::write(root.join("src/ui").join(&file), local).unwrap();
        std::fs::write(root.join(".chadcn/base").join(&file), "old").unwrap();
    }
    set_config(&root, &older);
    let before = std::fs::read_to_string(root.join("chadcn.json")).unwrap();

    let error = App::open(&root).unwrap().update().unwrap_err().to_string();
    assert!(error.contains("card.css"), "{error}");
    for (file, content) in [
        ("src/ui/badge.css", "old"),
        ("src/ui/card.css", "binary\0"),
        (".chadcn/base/badge.css", "old"),
        (".chadcn/base/card.css", "old"),
        ("chadcn.json", before.as_str()),
    ] {
        assert_eq!(
            std::fs::read_to_string(root.join(file)).unwrap(),
            content,
            "{file}"
        );
    }
    assert!(!root.join(".chadcn/base/card.css.new").exists());
}
