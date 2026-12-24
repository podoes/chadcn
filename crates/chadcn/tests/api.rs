//! The runtime crate through its public API.

use chadcn::{Attributes, Attrs, Tag};

fn render(extra: &Attrs) -> String {
    let mut out = String::new();
    Tag::open(&mut out, "button")
        .attr("type", "button")
        .finish(&["cn-button", ""], extra);
    out
}

#[test]
fn values_are_escaped_and_classes_merge() {
    let extra = Attrs::default()
        .attr("title", "\"><script>")
        .attr("class", "a\"b")
        .class("wide")
        .flag("data-indicator:saving");
    assert_eq!(
        render(&extra),
        "<button type=\"button\" class=\"cn-button a&quot;b wide\" \
         title=\"&quot;&gt;&lt;script&gt;\" data-indicator:saving>"
    );
}

#[test]
#[should_panic(expected = "not an attribute name")]
fn a_name_that_would_break_out_is_rejected() {
    let _ = Attrs::default().attr("x onclick=alert(1)", "");
}

#[test]
#[should_panic(expected = "already sets `type`")]
fn overriding_a_components_own_attribute_is_reported() {
    render(&Attrs::default().attr("type", "submit"));
}

#[test]
fn a_value_that_looks_like_an_attribute_is_not_a_duplicate() {
    render(&Attrs::default().attr("title", "x type="));
}

#[test]
fn script_data_cannot_leave_its_string() {
    assert_eq!(
        chadcn::js_string("\\');\n</script>"),
        r"'\\\');\u000a\u003c/script>'"
    );
}

#[test]
fn the_class_check_names_the_file_the_line_and_the_class() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("classes");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.css"), ".cn-ok, .cn-ok:hover { --cn-x: 1 }").unwrap();
    std::fs::write(
        dir.join("a.rs"),
        "// cn-comment\nlet a = \"cn-ok cn-nope\"; html! { .cn-extra {} \"cn-built-{x}\" };\n",
    )
    .unwrap();
    let found: Vec<String> = chadcn::check::classes(&dir, &[".cn-extra {}"])
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].ends_with("a.rs:2: no CSS rule for `cn-nope`"),
        "{found:?}"
    );
    assert!(
        found[1].contains("`cn-built-` (write whole class names"),
        "{found:?}"
    );
}
