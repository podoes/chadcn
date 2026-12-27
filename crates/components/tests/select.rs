//! The select in a real browser: styling its open list must not cost it its name or the
//! keyboard.

use std::path::Path;

use chadcn::{Attributes, Label};
use chadcn_components::field::SelectField;
use chadcn_look::{Key, Page, find};
use maud::Render;
use serde_json::json;

#[test]
fn a_select_keeps_its_name_and_can_be_chosen_from_with_the_keyboard() {
    let field = SelectField::new(Label("Region"), "region")
        .option("eu", "Europe")
        .option("us", "United States")
        .option("ap", "Asia Pacific")
        .render()
        .into_string();
    let parts = chadcn_components::PARTS
        .iter()
        .filter(|part| ["base", "field"].contains(&part.name));
    let css: String = [chadcn_registry::catalog::theme("neutral").unwrap()]
        .into_iter()
        .chain(parts.map(|part| part.css))
        .collect();
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("select.html");
    std::fs::write(
        &file,
        format!("<!doctype html><style>{css}</style><body>{field}"),
    )
    .unwrap();

    let mut page = Page::open(&find(None).unwrap()).unwrap();
    page.viewport(800, 600, None).unwrap();
    page.goto(&format!("file://{}", file.display())).unwrap();

    let tree = page
        .call("Accessibility.getFullAXTree", &json!({}))
        .unwrap();
    let names: Vec<(&str, &str)> = tree["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["role"]["value"] == "combobox")
        .map(|n| {
            (
                n["role"]["value"].as_str().unwrap(),
                n["name"]["value"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(names, [("combobox", "Region")]);

    page.eval("document.querySelector('select').focus()")
        .unwrap();
    // Open, move to the second option, choose it.
    for key in [Key::Enter, Key::ArrowDown, Key::Enter] {
        page.press(key).unwrap();
        page.settle().unwrap();
    }
    let state = page
        .eval(
            "[document.querySelector('select').value, \
             document.activeElement === document.querySelector('select')]",
        )
        .unwrap();
    assert_eq!(state, json!(["us", true]));
}

#[test]
fn the_arrow_stays_inside_a_select_made_narrower() {
    let field = SelectField::new(Label("Environment"), "environment")
        .option("", "All environments")
        .class("narrow")
        .render()
        .into_string();
    let parts = chadcn_components::PARTS
        .iter()
        .filter(|part| ["base", "icon", "field"].contains(&part.name));
    let css: String = [chadcn_registry::catalog::theme("neutral").unwrap()]
        .into_iter()
        .chain(parts.map(|part| part.css))
        .collect();
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("narrow-select.html");
    std::fs::write(
        &file,
        format!("<!doctype html><style>{css} .narrow {{ max-width: 300px; }}</style><body>{field}"),
    )
    .unwrap();

    let mut page = Page::open(&find(None).unwrap()).unwrap();
    page.viewport(800, 600, None).unwrap();
    page.goto(&format!("file://{}", file.display())).unwrap();
    let measured = page
        .eval(
            "(() => { const box = document.querySelector('select').getBoundingClientRect(); \
             const arrow = document.querySelector('.cn-select > .cn-icon').getBoundingClientRect(); \
             return [box.width, Math.round(box.right - arrow.right)]; })()",
        )
        .unwrap();
    assert_eq!(measured, json!([300, 14]));
}
