//! Where the components that answer a need are: the file and line to open.
//!
//! [`search()`](crate::search::search) ranks them; this points into their sources.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::catalog::{self, Component};
use crate::search::{search, shared, texts};
use crate::{App, Error, docs};

/// A component that matches.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Hit {
    /// The component.
    pub name: &'static str,
    /// The file with the best matching line: the app's copy, or the library's source.
    pub file: PathBuf,
    /// That line, counted from 1.
    pub line: usize,
    /// Whether the app owns a copy.
    pub ejected: bool,
    /// What that line says.
    pub text: String,
}

/// The components that fit `need`, best first, each with the line that says so.
///
/// `root` is an app, or any directory of a workspace that has the library.
///
/// # Errors
/// If `chadcn.json` or an ejected file cannot be read.
pub fn find(root: &Path, need: &str) -> Result<Vec<Hit>, Error> {
    let all = docs::all(root)?;
    let app = match App::open(root) {
        Ok(app) => Some(app),
        Err(Error::NotInitialised(_)) => None,
        Err(error) => return Err(error),
    };
    let library = library(root);
    search(need, &all)
        .into_iter()
        .map(|d| {
            let component = catalog::component(d.name)?;
            let own = app
                .as_ref()
                .filter(|app| app.ejected().any(|name| name == d.name))
                .map(|app| app.components_dir().join(format!("{0}/{0}.rs", d.name)));
            let copy = own
                .as_ref()
                .map(|path| {
                    std::fs::read_to_string(path).map_err(|source| Error::Io {
                        path: path.clone(),
                        source,
                    })
                })
                .transpose()?;
            let rust = copy.as_deref().unwrap_or(component.rust);
            let (in_examples, line, text) = best_line(need, component, rust);
            let source = |file: &str| library.join(component.dir).join(file);
            let file = match own {
                _ if in_examples => source("examples.rs"),
                Some(own) => own,
                None => source(&format!("{}.rs", d.name)),
            };
            let shown = root.canonicalize().ok();
            let file = shown
                .and_then(|root| file.strip_prefix(root).map(Path::to_path_buf).ok())
                .unwrap_or(file);
            Ok(Hit {
                name: component.name,
                file,
                line,
                ejected: copy.is_some(),
                text,
            })
        })
        .collect()
}

/// The first of the lines that share the most words with `need`, among the docs and types
/// of `rust` and the visible texts of the gallery; the first type if none shares any.
/// Says whether the line is in `examples.rs`.
fn best_line(need: &str, component: &Component, rust: &str) -> (bool, usize, String) {
    let docs = (1..).zip(rust.lines()).filter_map(|(number, line)| {
        let line = line.trim_start();
        let text = line
            .strip_prefix("//!")
            .or_else(|| line.strip_prefix("///"))
            .or_else(|| line.starts_with("pub struct ").then_some(line))?;
        Some((false, number, text.trim()))
    });
    let examples = (1..)
        .zip(component.examples.lines())
        .flat_map(|(number, line)| texts(line).map(move |text| (true, number, text)));
    let mut best = (0, false, 1, component.name);
    let mut first_type = None;
    for (in_examples, number, text) in docs.chain(examples) {
        if first_type.is_none() && text.starts_with("pub struct ") {
            first_type = Some((number, text));
        }
        let count = shared(need, text);
        if count > best.0 {
            best = (count, in_examples, number, text);
        }
    }
    match first_type {
        Some((number, text)) if best.0 == 0 => (false, number, text.to_owned()),
        _ => (best.1, best.2, best.3.to_owned()),
    }
}

/// The library's `src` as cargo resolved it for `root`, so that the answer is a file that
/// can be opened; a relative name when cargo cannot say.
fn library(root: &Path) -> PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let manifest = Command::new(cargo)
        .args(["metadata", "--format-version=1", "--offline"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| serde_json::from_slice::<serde_json::Value>(&output.stdout).ok())
        .and_then(|metadata| {
            let packages = metadata["packages"].as_array()?;
            let library = packages.iter().find(|p| p["name"] == "chadcn-components")?;
            library["manifest_path"].as_str().map(PathBuf::from)
        });
    match manifest.as_deref().and_then(Path::parent) {
        Some(dir) => dir.join("src"),
        None => PathBuf::from("chadcn-components/src"),
    }
}
