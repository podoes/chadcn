use maud::html;
macro_rules! field {
    (label: $label:expr, name: $name:expr, $($attr:tt)*) => { html! { label for=($name) { ($label) } input name=($name) $($attr)*; } };
}
fn main() { let _ = field!(name: "email",); }
