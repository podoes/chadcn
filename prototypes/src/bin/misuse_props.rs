#![allow(dead_code)]
#[path = "../props.rs"] mod props;
fn main() { let mut s = String::new(); props::field(&mut s, &props::FieldProps { name: "Email", label: "email", ..Default::default() });
    props::field(&mut s, &props::FieldProps { name: "email", ..Default::default() }); println!("{s}") }
