//! What an application's sources get wrong, with where it is and how to fix it.
//!
//! The class and token rules are those of [`chadcn::check`], which the application also
//! runs as a test. On top of them this reads the `html!` of each file and finds markup a
//! component covers, controls without an accessible name and views with two main actions.
//! Files under the components directory are the app's copies of chadcn and are only
//! checked for classes, tokens and colours.

mod markup;
mod rules;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{App, Error};

/// One broken rule.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Finding {
    /// The file.
    pub file: PathBuf,
    /// The line, counted from 1.
    pub line: usize,
    /// The rule's stable name.
    pub rule: &'static str,
    /// What is wrong.
    pub message: String,
    /// What to do about it.
    pub fix: String,
    /// The replacement [`fix`] makes, when it cannot change what the page looks like or
    /// does.
    edit: Option<(String, String)>,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}: {}; fix: {}",
            self.file.display(),
            self.line,
            self.rule,
            self.message,
            self.fix
        )
    }
}

impl Finding {
    /// Whether [`fix`] repairs this by itself.
    #[must_use]
    pub fn fixable(&self) -> bool {
        self.edit.is_some()
    }
}

/// Checks the sources under `dir`. If `dir` is in an application with a `chadcn.json`,
/// its components directory is recognised and its theme is used for [`fix`].
///
/// # Errors
/// If a source cannot be read.
pub fn run(dir: &Path) -> Result<Vec<Finding>, Error> {
    let io = |source| Error::Io {
        path: dir.to_path_buf(),
        source,
    };
    let absolute = dir.canonicalize().map_err(io)?;
    let app = absolute
        .ancestors()
        .find(|a| a.join(crate::install::CONFIG).is_file())
        .map(App::open)
        .transpose()?;
    let owned = app.as_ref().map(App::components_dir);
    let installed: Vec<&str> = app.iter().flat_map(App::installed).collect();
    let tokens = match &owned {
        Some(owned) => rules::plain_tokens(&owned.join(chadcn::check::THEME_FILE))?,
        None => BTreeMap::new(),
    };

    let mut findings: Vec<Finding> = chadcn::check::app(dir, &[])
        .map_err(io)?
        .into_iter()
        .map(|found| {
            let mut finding = Finding {
                file: found.file().to_path_buf(),
                line: found.line(),
                rule: found.rule().name(),
                message: found.message(),
                fix: found.fix(),
                edit: None,
            };
            if found.rule() == chadcn::check::Rule::RawColour {
                rules::use_token(&mut finding, &tokens);
            }
            finding
        })
        .collect();

    for file in chadcn::check::sources(dir).map_err(io)? {
        if file.extension().is_none_or(|e| e != "rs")
            || owned
                .as_ref()
                .is_some_and(|owned| file.canonicalize().is_ok_and(|f| f.starts_with(owned)))
        {
            continue;
        }
        let source = std::fs::read_to_string(&file).map_err(|source| Error::Io {
            path: file.clone(),
            source,
        })?;
        rules::markup(&file, &source, &installed, &tokens, &mut findings);
    }
    findings.sort_by(|a, b| (&a.file, a.line, a.rule).cmp(&(&b.file, b.line, b.rule)));
    findings.dedup();
    Ok(findings)
}

/// Makes the replacements that cannot change behaviour and returns how many it made.
///
/// Today that is one kind: a colour written by hand that the app's theme gives exactly
/// one token, with that value in light and dark, becomes the token.
///
/// # Errors
/// If a file cannot be read or written.
pub fn fix(findings: &[Finding]) -> Result<usize, Error> {
    let mut made = 0;
    let mut files: BTreeMap<&Path, Vec<(usize, &(String, String))>> = BTreeMap::new();
    for finding in findings {
        if let Some(edit) = &finding.edit {
            files
                .entry(&finding.file)
                .or_default()
                .push((finding.line, edit));
        }
    }
    for (file, edits) in files {
        let io = |source| Error::Io {
            path: file.to_path_buf(),
            source,
        };
        let text = std::fs::read_to_string(file).map_err(io)?;
        let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
        for (number, (from, to)) in edits {
            let Some(line) = lines.get_mut(number - 1) else {
                continue;
            };
            made += line.matches(from.as_str()).count().min(1);
            *line = line.replacen(from.as_str(), to, 1);
        }
        std::fs::write(file, lines.concat()).map_err(io)?;
    }
    Ok(made)
}

/// The findings as a JSON array of `{file, line, rule, message, fix}`.
#[must_use]
pub fn to_json(findings: &[Finding]) -> String {
    let list: Vec<_> = findings
        .iter()
        .map(|f| {
            json!({
                "file": f.file.display().to_string(),
                "line": f.line,
                "rule": f.rule,
                "message": f.message,
                "fix": f.fix,
            })
        })
        .collect();
    format!("{:#}", serde_json::Value::Array(list))
}
