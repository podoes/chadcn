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
fn the_check_names_the_file_the_line_the_rule_and_the_fix() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("check");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.css"), ":root { --cn-ink: #000000; }").unwrap();
    std::fs::write(
        dir.join("a.css"),
        ".cn-ok:hover { color: var(--cn-ink) }\n#add { color: var(--cn-gone); border-color: #fff }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("a.rs"),
        "// cn-comment\nlet a = \"cn-ok cn-nope\"; let b = format!(\"cn-built-{x}\");\n",
    )
    .unwrap();
    let found: Vec<(String, usize, &str)> = chadcn::check::app(&dir, &[])
        .unwrap()
        .iter()
        .map(|f| {
            assert!(!f.fix().is_empty());
            let file = f.file().file_name().unwrap().to_string_lossy().into_owned();
            (file, f.line(), f.rule().name())
        })
        .collect();
    assert_eq!(
        found,
        [
            ("a.css".to_owned(), 2, "unknown-token"),
            ("a.css".to_owned(), 2, "raw-colour"),
            ("a.rs".to_owned(), 2, "unknown-class"),
            ("a.rs".to_owned(), 2, "built-class"),
        ]
    );
}
