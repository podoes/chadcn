//! The toast's script in a real browser: it must not leave while it is pointed at or
//! focused.

use std::path::Path;

use chadcn::Attributes;
use chadcn_components::toast::{Toast, ToastRegion};
use chadcn_look::{Page, find};
use maud::Render;

#[test]
fn a_toast_stays_while_it_is_pointed_at_or_focused() {
    let toast = ToastRegion::new().toast(Toast::new("Deployed").attr("data-test", "1"));
    let script = chadcn_registry::catalog::component("toast")
        .unwrap()
        .js
        .unwrap();
    // 300 ms instead of 6 s; the region sits in the top left corner without its styles.
    let html = toast
        .render()
        .into_string()
        .replace("data-cn-timeout=\"6000\"", "data-cn-timeout=\"300\"");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("toast.html");
    std::fs::write(
        &file,
        format!("<!doctype html><body>{html}<script>{script}</script>"),
    )
    .unwrap();

    let mut page = Page::open(&find(None).unwrap()).unwrap();
    page.viewport(800, 600, None).unwrap();
    let there = |page: &mut Page| {
        std::thread::sleep(std::time::Duration::from_millis(600));
        page.eval("!!document.querySelector('.cn-toast')").unwrap() == true
    };
    let load = |page: &mut Page| {
        page.goto(&format!("file://{}", file.display())).unwrap();
        let at = page
            .eval(
                "(r => [r.x + 5, r.y + 5])(document.querySelector('.cn-toast')\
                 .getBoundingClientRect())",
            )
            .unwrap();
        (at[0].as_f64().unwrap(), at[1].as_f64().unwrap())
    };
    let focus = "document.querySelector('.cn-toast button').focus()";
    let blur = "document.activeElement.blur()";

    // Focused, then the pointer passes over it.
    let (x, y) = load(&mut page);
    page.eval(focus).unwrap();
    page.hover(x, y).unwrap();
    page.hover(700.0, 500.0).unwrap();
    assert!(there(&mut page), "left while focused");

    // Pointed at, then focus comes and goes.
    let (x, y) = load(&mut page);
    page.hover(x, y).unwrap();
    page.eval(focus).unwrap();
    page.eval(blur).unwrap();
    assert!(there(&mut page), "left while pointed at");

    // Neither: it leaves.
    page.hover(700.0, 500.0).unwrap();
    assert!(!there(&mut page), "stayed after both ended");
}
