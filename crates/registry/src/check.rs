//! The class and token check of [`chadcn::check`], with output for people and tools.

use std::path::Path;

pub use chadcn::check::{Finding, Rule};
use serde_json::json;

use crate::Error;

/// Checks the sources under `dir`.
///
/// # Errors
/// If they cannot be read.
pub fn run(dir: &Path) -> Result<Vec<Finding>, Error> {
    chadcn::check::app(dir, &[]).map_err(|source| Error::Io {
        path: dir.to_path_buf(),
        source,
    })
}

/// The findings as a JSON array of `{file, line, rule, message, fix}`.
#[must_use]
pub fn to_json(findings: &[Finding]) -> String {
    let list: Vec<_> = findings
        .iter()
        .map(|f| {
            json!({
                "file": f.file().display().to_string(),
                "line": f.line(),
                "rule": f.rule().name(),
                "message": f.message(),
                "fix": f.fix(),
            })
        })
        .collect();
    format!("{:#}", serde_json::Value::Array(list))
}
