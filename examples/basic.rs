//! Run with `cargo run --example basic -- 1.2.3`.

use std::env;

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "1.2.3".to_owned());
    match chadcn::parse_version(&input) {
        Ok(version) => println!("parsed {version}"),
        Err(err) => eprintln!("error: {err}"),
    }
}
