//! The class check: every `cn-*` class written in Rust has a CSS rule.
//!
//! chadcn classes start with `cn-`, so the check finds them however they are written
//! (`class="cn-x"`, `.cn-x`, a `const`, an array) without parsing maud.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

const PREFIX: &str = "cn-";

/// A class used in a Rust file that no stylesheet defines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unknown {
    file: PathBuf,
    line: usize,
    class: String,
}

impl std::fmt::Display for Unknown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { file, line, class } = self;
        write!(f, "{}:{line}: no CSS rule for `{class}`", file.display())?;
        if class.ends_with('-') {
            write!(
                f,
                " (write whole class names, do not build them at run time)"
            )?;
        }
        Ok(())
    }
}

/// Checks every `.rs` file under `dir` against the rules in the stylesheets under `dir`
/// and in `extra_css`, and returns the classes nothing defines.
///
/// Lines that start with `//` are skipped.
///
/// ```no_run
/// let unknown = chadcn::check::classes("src".as_ref(), &[])?;
/// assert!(unknown.is_empty(), "{unknown:#?}");
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// # Errors
/// If `dir` or a file in it cannot be read.
pub fn classes(dir: &Path, extra_css: &[&str]) -> io::Result<Vec<Unknown>> {
    let mut rust = Vec::new();
    let mut css = String::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                rust.push((std::fs::read_to_string(&path)?, path));
            } else if path.extension().is_some_and(|e| e == "css") {
                css.push_str(&std::fs::read_to_string(&path)?);
            }
        }
    }
    let mut known = BTreeSet::new();
    for sheet in extra_css.iter().copied().chain([css.as_str()]) {
        known.extend(
            names(sheet)
                .filter(|(at, _)| sheet[..*at].ends_with('.'))
                .map(|(_, n)| n),
        );
    }
    let mut unknown = Vec::new();
    rust.sort_by(|a, b| a.1.cmp(&b.1));
    for (source, file) in &rust {
        for (number, line) in source.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for (_, class) in names(line) {
                if !known.contains(class) {
                    unknown.push(Unknown {
                        file: file.clone(),
                        line: number + 1,
                        class: class.to_owned(),
                    });
                }
            }
        }
    }
    Ok(unknown)
}

/// Every `cn-*` word in `text` with its byte position. A token such as `--cn-x` is not a class.
fn names(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    text.match_indices(PREFIX).filter_map(move |(at, _)| {
        if text[..at].chars().next_back().is_some_and(is_name) {
            return None;
        }
        let rest = &text[at..];
        let end = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
        Some((at, &rest[..end]))
    })
}
