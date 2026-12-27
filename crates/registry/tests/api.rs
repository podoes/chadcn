//! The registry and the install path, through the public API.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::path::{Path, PathBuf};
use std::process::Command;

use chadcn_registry::{
    App, ChangeKind, Description, Error, Init, catalog, check, describe, describe_all, find,
};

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
    // Its `assert!` names another field first.
    let code = describe("one_time_code").unwrap();
    let digits = code.types[0].properties.iter().find(|p| p.name == "digits");
    assert_eq!(digits.unwrap().default, "6");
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
fn everything_ejects_and_passes_the_check() {
    let root = scratch("all");
    let mut app = App::init(&root, Init::default()).unwrap();
    let names: Vec<&str> = catalog::COMPONENTS.iter().map(|c| c.name).collect();
    assert_eq!(app.eject(&names, false).unwrap().added.len(), names.len());
    let findings = check::run(&root.join("src")).unwrap();
    assert!(findings.is_empty(), "{}", check::to_json(&findings));
    assert!(app.diff().unwrap().is_empty());
    let button = std::fs::read_to_string(root.join("src/ui/button/button.rs")).unwrap();
    assert!(
        button.contains("//! ```ignore\n//! use chadcn::Attributes;\n//! use crate::ui::button"),
        "{button}"
    );
}

#[test]
fn eject_names_who_keeps_the_library_copy_and_can_take_them_along() {
    let root = scratch("users");
    let mut app = App::init(&root, Init::default()).unwrap();
    let done = app.eject(&["field"], false).unwrap();
    assert_eq!(done.added, ["field"]);
    // Every component drawn as a field is a user; `choice` stands for them.
    assert!(done.users.contains(&"choice"), "{:?}", done.users);
    let done = app.eject(&["button"], false).unwrap();
    assert_eq!(
        done.users,
        [
            "app_shell",
            "code_block",
            "command_menu",
            "confirm_dialog",
            "data_table",
            "date_range",
            "dialog",
            "drawer",
            "log_view",
            "toast"
        ]
    );
    let done = app.eject(&["button"], true).unwrap();
    assert_eq!(
        done.added,
        [
            "app_shell",
            "code_block",
            "command_menu",
            "confirm_dialog",
            "data_table",
            "date_range",
            "dialog",
            "drawer",
            "log_view",
            "toast"
        ]
    );
    assert!(done.users.is_empty());
    let module = std::fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    for part in [
        "pub use chadcn_components::*;",
        "#[path = \"dialog/dialog.rs\"]\npub mod dialog;",
        "include_str!(\"button/button.css\")",
    ] {
        assert!(module.contains(part), "missing {part} in {module}");
    }
    assert!(!module.contains("pub mod icon;"), "{module}");
}

fn defines(d: &Description, name: &str) -> bool {
    let mut types = d.types.iter().map(|t| &t.name);
    types.any(|t| t == name) || d.variants.iter().any(|v| v.name == name)
}

/// What keeps a call site compiling after an eject: a copy reaches its siblings only
/// through public items, and no public signature names another component's type.
#[test]
fn a_copy_of_any_component_fits_the_library_around_it() {
    let all = describe_all().unwrap();
    for component in &catalog::COMPONENTS {
        assert!(!component.rust.contains("pub(crate)"), "{}", component.name);
    }
    for d in &all {
        let params = d.types.iter().flat_map(|t| {
            let required = t.constructors.iter().flat_map(|c| &c.required);
            let required = required.map(|p| &p.ty);
            required.chain(t.properties.iter().flat_map(|p| &p.types))
        });
        for ty in params {
            let ty = ty.replace("Item =", "");
            for word in ty.split(|c: char| !c.is_alphanumeric()) {
                for other in all.iter().filter(|_| !defines(d, word)) {
                    assert!(
                        !defines(other, word),
                        "{} takes `{ty}` of {}: move the type to the `chadcn` crate",
                        d.name,
                        other.name
                    );
                }
            }
        }
    }
}

#[test]
fn an_edited_copy_is_reported_and_an_update_merges_into_it() {
    let root = scratch("update");
    let mut app = App::init(&root, Init::default()).unwrap();
    assert_eq!(app.eject(&["badge"], false).unwrap().added, ["badge"]);
    let css = root.join("src/ui/badge/badge.css");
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
    std::fs::write(root.join(".chadcn/base/badge/badge.css"), &older).unwrap();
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
    assert!(message(app.eject(&["buttn-typo"], false).unwrap_err()).contains("chadcn list"));
    std::fs::create_dir_all(root.join("src/ui/badge")).unwrap();
    std::fs::write(root.join("src/ui/badge/badge.rs"), "mine").unwrap();
    assert!(matches!(
        app.eject(&["badge"], false),
        Err(Error::Occupied(_))
    ));
    assert!(matches!(
        App::init(&root, Init::default()),
        Err(Error::AlreadyInitialised(_))
    ));
}

/// An app outside the workspace compiles and passes its class check without a warning,
/// from the library and, with the same code, after ejecting.
#[test]
fn an_app_compiles_before_and_after_ejecting() {
    let root = scratch("example-app");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"example-app\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
             [dependencies]\nchadcn = {{ path = {:?} }}\nchadcn-components = {{ path = {:?} }}\n\
             maud = \"0.27.0\"\n\n[workspace]\n",
            workspace.join("crates/chadcn"),
            workspace.join("crates/components")
        ),
    )
    .unwrap();
    // The same versions as the workspace, so nothing is downloaded.
    std::fs::copy(workspace.join("Cargo.lock"), root.join("Cargo.lock")).unwrap();
    std::fs::write(
        root.join("src/main.rs"),
        r#"//! An app that uses the components.
mod ui;

use chadcn::{Attributes, Id, Label};
use maud::{Render, html};
use ui::button::{Button, Variant};
use ui::choice::Switch;
use ui::dialog::Dialog;
use ui::field::Input;
use ui::icon;

fn main() {
    let page = html! {
        style { (maud::PreEscaped(&ui::ASSETS.css)) }
        (Input::new(Label("Email"), "email").flag("data-bind:email"))
        (Switch::new(Label("News"), "news"))
        (Button::new("Save").icon(icon::PLUS).variant(Variant::Primary).submit())
        (Dialog::new(Id::new("d"), "Sure?"))
        script { (maud::PreEscaped(&ui::ASSETS.js)) }
    };
    let page = page.render().into_string();
    assert!(page.contains("data-ui=\"input\""));
    assert_eq!(page.matches("\n.cn-button {").count(), 1, "button styles, once");
    assert_eq!(page.matches("data-cn-reveal]").count(), 1, "field script, once");
}
"#,
    )
    .unwrap();
    let chadcn = |args: &[&str]| {
        let status = Command::new(env!("CARGO_BIN_EXE_chadcn"))
            .args(args)
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success(), "chadcn {args:?}");
    };
    let cargo = || {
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
    };
    chadcn(&["init"]);
    cargo();
    // `field` and `icon` while `choice` and `button` stay in the library.
    chadcn(&["eject", "field", "icon"]);
    cargo();
    chadcn(&["eject", "button", "choice", "--with-users"]);
    cargo();
}

fn hash(text: &str) -> String {
    format!("{:016x}", chadcn::fingerprint(text))
}

fn config(root: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(root.join("chadcn.json")).expect("init wrote it");
    serde_json::from_str(&text).expect("it is JSON")
}

fn set_config(root: &Path, config: &serde_json::Value) {
    std::fs::write(root.join("chadcn.json"), config.to_string()).expect("writable");
}

#[test]
fn update_brings_the_files_a_component_gained() {
    let root = scratch("gained");
    let mut app = App::init(&root, Init::default()).unwrap();
    app.eject(&["menu"], false).unwrap();
    // As ejected from a registry where `menu` had no script.
    let mut older = config(&root);
    older["components"]["menu"]
        .as_object_mut()
        .unwrap()
        .remove("menu/menu.js");
    set_config(&root, &older);
    std::fs::remove_file(root.join("src/ui/menu/menu.js")).unwrap();
    std::fs::remove_file(root.join(".chadcn/base/menu/menu.js")).unwrap();

    let mut app = App::open(&root).unwrap();
    assert_eq!(app.diff().unwrap().len(), 1);
    let changes = app.update().unwrap();
    assert_eq!(changes[0].kind, ChangeKind::Added);
    assert!(root.join("src/ui/menu/menu.js").exists());
    let module = std::fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(
        module.contains("include_str!(\"menu/menu.js\")"),
        "{module}"
    );
    assert!(app.diff().unwrap().is_empty());
}

#[test]
fn a_file_the_registry_dropped_is_removed_unless_it_was_edited() {
    let root = scratch("dropped");
    let mut app = App::init(&root, Init::default()).unwrap();
    app.eject(&["badge", "card"], false).unwrap();
    // Both components "had" a script once; the app edited the one of `card`.
    let mut older = config(&root);
    for (component, installed, local) in [("badge", "a()", "a()"), ("card", "b()", "mine()")] {
        older["components"][component][format!("{component}/{component}.js")] =
            hash(installed).into();
        std::fs::write(
            root.join(format!("src/ui/{component}/{component}.js")),
            local,
        )
        .unwrap();
        std::fs::write(
            root.join(format!(".chadcn/base/{component}/{component}.js")),
            installed,
        )
        .unwrap();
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
    assert!(!root.join("src/ui/badge/badge.js").exists());
    assert_eq!(
        std::fs::read_to_string(root.join("src/ui/card/card.js")).unwrap(),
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
    app.eject(&["badge", "card"], false).unwrap();
    // Both stylesheets are outdated. `badge.css` was not edited, `card.css` was made
    // into something `git merge-file` refuses.
    let mut older = config(&root);
    for (component, local) in [("badge", "old"), ("card", "binary\0")] {
        let file = format!("{component}/{component}.css");
        older["components"][component][&file] = hash("old").into();
        std::fs::write(root.join("src/ui").join(&file), local).unwrap();
        std::fs::write(root.join(".chadcn/base").join(&file), "old").unwrap();
    }
    set_config(&root, &older);
    let before = std::fs::read_to_string(root.join("chadcn.json")).unwrap();

    let error = App::open(&root).unwrap().update().unwrap_err().to_string();
    assert!(error.contains("card.css"), "{error}");
    for (file, content) in [
        ("src/ui/badge/badge.css", "old"),
        ("src/ui/card/card.css", "binary\0"),
        (".chadcn/base/badge/badge.css", "old"),
        (".chadcn/base/card/card.css", "old"),
        ("chadcn.json", before.as_str()),
    ] {
        assert_eq!(
            std::fs::read_to_string(root.join(file)).unwrap(),
            content,
            "{file}"
        );
    }
    assert!(!root.join(".chadcn/base/card/card.css.new").exists());
}

#[test]
fn find_points_at_the_line_that_says_it_in_the_apps_copy() {
    let root = scratch("find");
    let first = |need| find(&root, need).unwrap().remove(0);
    // A visible text of the gallery that nothing else says.
    let server = first("Nuremberg");
    assert_eq!(server.name, "field");
    assert!(
        server.file.ends_with("forms/field/examples.rs"),
        "{server:?}"
    );
    assert!(server.text.contains("Nuremberg"), "{server:?}");

    let mut app = App::init(&root, Init::default()).unwrap();
    app.eject(&["button"], false).unwrap();
    let copy = root.join("src/ui/button/button.rs");
    let text = std::fs::read_to_string(&copy).unwrap();
    std::fs::write(&copy, format!("//! Mine.\n{text}")).unwrap();
    let hit = first("square button with only an icon");
    assert_eq!((hit.name, hit.ejected), ("button", true));
    assert_eq!(hit.file, Path::new("src/ui/button/button.rs"));
    let line = std::fs::read_to_string(&copy)
        .unwrap()
        .lines()
        .nth(hit.line - 1)
        .unwrap()
        .to_owned();
    assert!(line.contains("square button"), "{line}");
}

#[test]
fn remove_goes_back_to_the_library_but_keeps_changes_unless_forced() {
    let root = scratch("remove");
    let mut app = App::init(&root, Init::default()).unwrap();
    app.eject(&["badge", "card"], false).unwrap();
    let css = root.join("src/ui/card/card.css");
    std::fs::write(&css, "/* mine */").unwrap();

    // One changed copy refuses the whole call.
    let error = app.remove(&["badge", "card"], false).unwrap_err();
    assert!(matches!(error, Error::Changed(_)), "{error}");
    assert!(root.join("src/ui/badge/badge.rs").exists());
    assert!(matches!(
        app.remove(&["button"], false).unwrap_err(),
        Error::NotEjected(_)
    ));
    assert!(matches!(
        app.remove(&["theme"], true).unwrap_err(),
        Error::NotEjected(_)
    ));

    assert_eq!(app.remove(&["badge"], false).unwrap(), ["badge"]);
    assert!(!root.join("src/ui/badge").exists());
    assert!(!root.join(".chadcn/base/badge").exists());
    let module = std::fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(!module.contains("mod badge;"), "{module}");
    assert!(module.contains("mod card;"), "{module}");

    assert_eq!(app.remove(&["card"], true).unwrap(), ["card"]);
    assert!(!css.exists());
    assert_eq!(App::open(&root).unwrap().ejected().count(), 0);
}
