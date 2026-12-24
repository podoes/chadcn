//! Finds the components, so that adding one means adding its folder and nothing else.
//!
//! A component is `src/<group>/<name>/` holding `<name>.rs` and, if it has them,
//! `<name>.css`, `<name>.js` and `examples.rs` (its states in the gallery).
//!
//! The result is written into the source tree, not `OUT_DIR`, so that rustfmt and editors
//! follow the modules like hand written ones. It is checked in and only written on change.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

struct Found {
    /// `group/name/`.
    dir: String,
    css: bool,
    js: bool,
    examples: bool,
}

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=build.rs");
    let found = scan(Path::new("src"))?;
    write("src/all.rs", &library(&found))?;
    write("examples/gallery/all.rs", &gallery(&found))
}

fn scan(src: &Path) -> io::Result<BTreeMap<String, Found>> {
    let mut found = BTreeMap::new();
    for group in std::fs::read_dir(src)? {
        let group = group?;
        if !group.path().is_dir() {
            continue;
        }
        for folder in std::fs::read_dir(group.path())? {
            let base = folder?.path();
            if !base.is_dir() {
                continue;
            }
            let name = base.file_name().unwrap_or_default().to_string_lossy();
            assert!(
                base.join(format!("{name}.rs")).exists(),
                "{} needs {name}.rs",
                base.display()
            );
            let component = Found {
                dir: format!("{}/{name}/", group.file_name().to_string_lossy()),
                css: base.join(format!("{name}.css")).exists(),
                js: base.join(format!("{name}.js")).exists(),
                examples: base.join("examples.rs").exists(),
            };
            assert!(
                found.insert(name.into_owned(), component).is_none(),
                "there are two components called the same under {}",
                src.display()
            );
        }
    }
    Ok(found)
}

const HEADER: &str = "// Written by build.rs from the folders of `src`. Do not edit.\n\n";

fn library(found: &BTreeMap<String, Found>) -> String {
    let mut modules = String::new();
    let mut parts = String::from(
        "    Part { name: \"base\", css: include_str!(\"base.css\"), js: include_str!(\"base.js\") },\n",
    );
    let mut sources = String::new();
    for (name, c) in found {
        let dir = &c.dir;
        let file = |present: bool, file: String| {
            if present {
                format!("include_str!(\"{dir}{file}\")")
            } else {
                "\"\"".to_owned()
            }
        };
        let css = file(c.css, format!("{name}.css"));
        let js = file(c.js, format!("{name}.js"));
        let examples = file(c.examples, "examples.rs".to_owned());
        // Writing into a String cannot fail.
        let _ = write!(modules, "#[path = \"{dir}{name}.rs\"]\npub mod {name};\n");
        if c.css || c.js {
            let _ = writeln!(
                parts,
                "    Part {{ name: \"{name}\", css: {css}, js: {js} }},"
            );
        }
        let _ = writeln!(
            sources,
            "    Source {{ name: \"{name}\", dir: \"{dir}\", rust: include_str!(\"{dir}{name}.rs\"), \
             css: {css}, js: {js}, examples: {examples} }},"
        );
    }
    format!(
        "{HEADER}use chadcn::Part;\n\nuse crate::Source;\n\n{modules}\n\
         /// Every stylesheet and script, in the order they apply.\n#[rustfmt::skip]\n\
         pub const PARTS: &[Part] = &[\n{parts}];\n\n\
         /// Every component's files, for tools. An app that does not name it does not link it.\n\
         #[rustfmt::skip]\npub const SOURCES: &[Source] = &[\n{sources}];\n"
    )
}

fn gallery(found: &BTreeMap<String, Found>) -> String {
    let mut modules = String::new();
    let mut table = String::new();
    for (name, c) in found.iter().filter(|(_, c)| c.examples) {
        let dir = &c.dir;
        let _ = write!(
            modules,
            "#[path = \"../../src/{dir}examples.rs\"]\nmod {name};\n"
        );
        let _ = writeln!(table, "    (\"{name}\", {name}::STATES),");
    }
    format!(
        "{HEADER}use crate::states::Example;\n\n{modules}\n\
         /// The states each component folder brings.\n\
         #[rustfmt::skip]\n\
         pub(crate) const FOLDERS: &[(&str, &[Example])] = &[\n{table}];\n"
    )
}

fn write(path: &str, content: &str) -> io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|there| there == content) {
        return Ok(());
    }
    std::fs::write(path, content)
}
