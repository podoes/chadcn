use chadcn::{Attributes, Attrs, Id, Label, Tag};
use maud::{Markup, Render, html};

macro_rules! attributes {
    ($($t:ident),*) => {$(impl Attributes for $t<'_> { fn attrs_mut(&mut self) -> &mut Attrs { &mut self.attrs } })*};
}
attributes!(Button, Field);

#[derive(Debug)]
pub struct Button<'a> { label: &'a str, primary: bool, attrs: Attrs }
impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self { Self { label, primary: false, attrs: Attrs::default() } }
    pub fn primary(mut self) -> Self { self.primary = true; self }
}
impl Render for Button<'_> {
    fn render_to(&self, out: &mut String) {
        Tag::open(out, "button").attr("type", "button")
            .finish(&["cn-button", if self.primary { "cn-button-primary" } else { "" }], &self.attrs);
        self.label.render_to(out);
        out.push_str("</button>");
    }
}

#[derive(Debug)]
pub struct Field<'a> { label: Label<'a>, name: &'a str, value: Option<&'a str>, error: Option<&'a str>, attrs: Attrs }
impl<'a> Field<'a> {
    pub fn new(label: Label<'a>, name: &'a str) -> Self { Self { label, name, value: None, error: None, attrs: Attrs::default() } }
    pub fn value(mut self, v: &'a str) -> Self { self.value = Some(v); self }
    pub fn error(mut self, v: Option<&'a str>) -> Self { self.error = v; self }
}
impl Render for Field<'_> {
    fn render_to(&self, out: &mut String) {
        out.push_str("<div class=\"cn-field\">");
        Tag::open(out, "label").attr("for", self.name).finish(&["cn-label"], &Attrs::default());
        self.label.0.render_to(out);
        out.push_str("</label>");
        Tag::open(out, "input").attr("id", self.name).attr("name", self.name)
            .maybe("value", self.value).maybe("aria-invalid", self.error.map(|_| "true"))
            .finish(&["cn-input"], &self.attrs);
        if let Some(e) = self.error { html! { p class="cn-error" { (e) } }.render_to(out); }
        out.push_str("</div>");
    }
}

#[derive(Debug)]
pub struct Dialog<'a> { id: Id<'a>, title: &'a str, body: Markup }
impl<'a> Dialog<'a> {
    pub fn new(id: Id<'a>, title: &'a str) -> Self { Self { id, title, body: Markup::default() } }
    pub fn body(mut self, body: Markup) -> Self { self.body = body; self }
}
impl Render for Dialog<'_> {
    fn render_to(&self, out: &mut String) {
        html! { dialog id=(self.id.as_str()) class="cn-dialog" { h2 { (self.title) } (self.body) } }.render_to(out);
    }
}

#[derive(Debug)]
pub struct Table<'a> { label: Label<'a>, columns: Vec<&'a str>, cells: Vec<Markup> }
impl<'a> Table<'a> {
    pub fn new(label: Label<'a>) -> Self { Self { label, columns: Vec::new(), cells: Vec::new() } }
    pub fn column(mut self, c: &'a str) -> Self { self.columns.push(c); self }
    pub fn row<const N: usize>(mut self, row: [Markup; N]) -> Self { self.cells.extend(row); self }
}
impl Render for Table<'_> {
    fn render_to(&self, out: &mut String) {
        html! { table class="cn-table" {
            caption { (self.label.0) }
            thead { tr { @for c in &self.columns { th { (c) } } } }
            tbody { @for r in self.cells.chunks(self.columns.len()) { tr { @for c in r { td { (c) } } } } }
        } }.render_to(out);
    }
}

#[derive(Debug)]
pub struct Menu<'a> { id: Id<'a>, trigger: &'a str, items: Vec<(&'a str, &'a str)> }
impl<'a> Menu<'a> {
    pub fn new(id: Id<'a>, trigger: &'a str) -> Self { Self { id, trigger, items: Vec::new() } }
    pub fn link(mut self, text: &'a str, href: &'a str) -> Self { self.items.push((text, href)); self }
}
impl Render for Menu<'_> {
    fn render_to(&self, out: &mut String) {
        html! {
            button popovertarget=(self.id.as_str()) { (self.trigger) }
            div id=(self.id.as_str()) popover role="menu" class="cn-menu" { @for (t, h) in &self.items { a role="menuitem" href=(h) { (t) } } }
        }.render_to(out);
    }
}

pub fn page(out: &mut String, app: &str, error: Option<&str>) {
    Button::new("Deploy").primary().attr("data-on:click", "@post('/deploy')").render_to(out);
    Field::new(Label("Email"), "email").value("a@b.c").error(error).attr("data-bind:email", "").render_to(out);
    Dialog::new(Id::new("del"), app).body(html! { "Sure?" }).render_to(out);
    Table::new(Label("Deploys")).column("Commit").column("State")
        .row([html! { "a1b2" }, html! { "ok" }]).row([html! { "c3d4" }, html! { "failed" }]).render_to(out);
    Menu::new(Id::new("m"), "Actions").link("Open", "/a").link("Logs", "/a/logs").render_to(out);
}
