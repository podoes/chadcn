#![allow(dead_code)]
#[path = "../builder.rs"] mod builder;
fn main() { let _ = builder::Field::new("email", "Email"); }
