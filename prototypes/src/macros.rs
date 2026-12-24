// maud's own `html!` forwards literal attributes, so each component is a macro whose
// trailing tokens are spliced into the element.
use maud::{Render, html};

macro_rules! button {
    ($label:expr, $($attr:tt)*) => { html! { button type="button" class="cn-button cn-button-primary" $($attr)* { ($label) } } };
}
macro_rules! field {
    (label: $label:expr, name: $name:expr, value: $value:expr, error: $error:expr, $($attr:tt)*) => {
        html! { div class="cn-field" {
            label class="cn-label" for=($name) { ($label) }
            input class="cn-input" id=($name) name=($name) value=($value) aria-invalid=[$error.map(|_| "true")] $($attr)*;
            @if let Some(e) = $error { p class="cn-error" { (e) } }
        } }
    };
}
macro_rules! dialog {
    (id: $id:expr, title: $title:expr, $($body:tt)*) => { html! { dialog id=($id) class="cn-dialog" { h2 { ($title) } $($body)* } } };
}
macro_rules! table {
    (label: $label:expr, columns: [$($c:expr),*], rows: [$([$($cell:expr),*]),*]) => {
        html! { table class="cn-table" { caption { ($label) } thead { tr { $(th { ($c) })* } } tbody { $(tr { $(td { ($cell) })* })* } } }
    };
}
macro_rules! menu {
    (id: $id:expr, trigger: $t:expr, $($text:expr => $href:expr),*) => {
        html! { button popovertarget=($id) { ($t) } div id=($id) popover role="menu" class="cn-menu" { $(a role="menuitem" href=($href) { ($text) })* } }
    };
}

pub fn page(out: &mut String, app: &str, error: Option<&str>) {
    button!("Deploy", "data-on:click"="@post('/deploy')").render_to(out);
    field!(label: "Email", name: "email", value: "a@b.c", error: error, "data-bind:email").render_to(out);
    dialog!(id: "del", title: app, "Sure?").render_to(out);
    table!(label: "Deploys", columns: ["Commit", "State"], rows: [["a1b2", "ok"], ["c3d4", "failed"]]).render_to(out);
    menu!(id: "m", trigger: "Actions", "Open" => "/a", "Logs" => "/a/logs").render_to(out);
}
