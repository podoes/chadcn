use chadcn::{Attrs, Id, Label, Tag};
use maud::{Markup, Render, html};

#[derive(Debug, Default)]
pub struct ButtonProps<'a> { pub label: &'a str, pub primary: bool, pub attrs: Attrs }
pub fn button(out: &mut String, p: &ButtonProps<'_>) {
    Tag::open(out, "button").attr("type", "button")
        .finish(&["cn-button", if p.primary { "cn-button-primary" } else { "" }], &p.attrs);
    p.label.render_to(out);
    out.push_str("</button>");
}
#[derive(Debug, Default)]
pub struct FieldProps<'a> { pub label: &'a str, pub name: &'a str, pub value: Option<&'a str>, pub error: Option<&'a str>, pub attrs: Attrs }
pub fn field(out: &mut String, p: &FieldProps<'_>) {
    out.push_str("<div class=\"cn-field\">");
    Tag::open(out, "label").attr("for", p.name).finish(&["cn-label"], &Attrs::default());
    Label(p.label).0.render_to(out);
    out.push_str("</label>");
    Tag::open(out, "input").attr("id", p.name).attr("name", p.name)
        .maybe("value", p.value).maybe("aria-invalid", p.error.map(|_| "true"))
        .finish(&["cn-input"], &p.attrs);
    if let Some(e) = p.error { html! { p class="cn-error" { (e) } }.render_to(out); }
    out.push_str("</div>");
}
pub struct DialogProps<'a> { pub id: Id<'a>, pub title: &'a str, pub body: Markup }
pub fn dialog(out: &mut String, p: &DialogProps<'_>) {
    html! { dialog id=(p.id.as_str()) class="cn-dialog" { h2 { (p.title) } (p.body) } }.render_to(out);
}
pub struct TableProps<'a> { pub label: &'a str, pub columns: &'a [&'a str], pub rows: Vec<Vec<Markup>> }
pub fn table(out: &mut String, p: &TableProps<'_>) {
    html! { table class="cn-table" {
        caption { (p.label) }
        thead { tr { @for c in p.columns { th { (c) } } } }
        tbody { @for r in &p.rows { tr { @for c in r { td { (c) } } } } }
    } }.render_to(out);
}
pub struct MenuProps<'a> { pub id: Id<'a>, pub trigger: &'a str, pub items: &'a [(&'a str, &'a str)] }
pub fn menu(out: &mut String, p: &MenuProps<'_>) {
    html! {
        button popovertarget=(p.id.as_str()) { (p.trigger) }
        div id=(p.id.as_str()) popover role="menu" class="cn-menu" { @for (t, h) in p.items { a role="menuitem" href=(h) { (t) } } }
    }.render_to(out);
}

pub fn page(out: &mut String, app: &str, error: Option<&str>) {
    let mut attrs = Attrs::default();
    attrs.set("data-on:click", "@post('/deploy')");
    button(out, &ButtonProps { label: "Deploy", primary: true, attrs });
    let mut attrs = Attrs::default();
    attrs.set("data-bind:email", "");
    field(out, &FieldProps { label: "Email", name: "email", value: Some("a@b.c"), error, attrs });
    dialog(out, &DialogProps { id: Id::new("del"), title: app, body: html! { "Sure?" } });
    table(out, &TableProps { label: "Deploys", columns: &["Commit", "State"],
        rows: vec![vec![html! { "a1b2" }, html! { "ok" }], vec![html! { "c3d4" }, html! { "failed" }]] });
    menu(out, &MenuProps { id: Id::new("m"), trigger: "Actions", items: &[("Open", "/a"), ("Logs", "/a/logs")] });
}
