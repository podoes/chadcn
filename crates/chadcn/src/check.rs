//! The check an application runs over its sources: every `cn-*` class and token has a
//! definition, and no component stylesheet names a colour.
//!
//! chadcn classes start with `cn-`, so the check finds them however they are written
//! (`class="cn-x"`, `.cn-x`, a `const`, an array) without parsing maud.

use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// The one stylesheet that may name colours.
pub const THEME_FILE: &str = "theme.css";

/// Which rule a [`Finding`] breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rule {
    /// A class without a CSS rule.
    UnknownClass,
    /// A class name put together at run time, which cannot be checked.
    BuiltClass,
    /// A `var(--cn-*)` no stylesheet defines. With a fallback it is a setting an app may
    /// make, not a mistake.
    UnknownToken,
    /// A colour written outside the theme.
    RawColour,
}

impl Rule {
    /// The rule's stable name, as in the JSON output.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::UnknownClass => "unknown-class",
            Self::BuiltClass => "built-class",
            Self::UnknownToken => "unknown-token",
            Self::RawColour => "raw-colour",
        }
    }
}

/// One broken rule, with where it is and how to fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    file: PathBuf,
    line: usize,
    rule: Rule,
    subject: String,
}

impl Finding {
    /// The file.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The line, counted from 1.
    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    /// The rule.
    #[must_use]
    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// What is wrong.
    #[must_use]
    pub fn message(&self) -> String {
        let subject = &self.subject;
        match self.rule {
            Rule::UnknownClass => format!("no CSS rule for `{subject}`"),
            Rule::BuiltClass => format!("class name `{subject}…` is built at run time"),
            Rule::UnknownToken => format!("no stylesheet defines `{subject}`"),
            Rule::RawColour => format!("colour `{subject}` outside {THEME_FILE}"),
        }
    }

    /// What to do about it.
    #[must_use]
    pub fn fix(&self) -> String {
        let subject = &self.subject;
        match self.rule {
            Rule::UnknownClass => format!(
                "add `.{subject} {{}}` to a stylesheet, correct the spelling, or use the \
                 component that owns it (`chadcn list` shows them)"
            ),
            Rule::BuiltClass => {
                "write each class as a whole string literal and choose one with `match`".to_owned()
            }
            Rule::UnknownToken => {
                format!("define `{subject}` in {THEME_FILE}, or use a token that is already there")
            }
            Rule::RawColour => {
                format!("use `var(--cn-…)`; if no token fits, add one to {THEME_FILE} and use that")
            }
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}: {}; fix: {}",
            self.file.display(),
            self.line,
            self.rule.name(),
            self.message(),
            self.fix()
        )
    }
}

/// Checks every `.rs` and `.css` file under `dir`. `extra_css` are stylesheets kept
/// elsewhere, whose classes and tokens count as defined.
///
/// Lines of Rust that start with `//` are skipped.
///
/// ```no_run
/// let found = chadcn::check::app("src".as_ref(), &[])?;
/// assert!(found.is_empty(), "{found:#?}");
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// # Errors
/// If `dir` or a file in it cannot be read.
pub fn app(dir: &Path, extra_css: &[&str]) -> io::Result<Vec<Finding>> {
    let files = sources(dir)?
        .into_iter()
        .map(|path| Ok((std::fs::read_to_string(&path)?, path)))
        .collect::<io::Result<Vec<_>>>()?;

    let is_css = |path: &Path| path.extension().is_some_and(|e| e == "css");
    let mut classes = BTreeSet::new();
    let mut tokens = BTreeSet::new();
    let own = files
        .iter()
        .filter(|(_, path)| is_css(path))
        .map(|(css, _)| css.as_str());
    for css in extra_css.iter().copied().chain(own) {
        classes.extend(
            words(css, "cn-")
                .filter(|(at, _)| css[..*at].ends_with('.'))
                .map(|(_, name)| name),
        );
        tokens.extend(
            words(css, "--cn-")
                .filter(|(at, name)| css[at + name.len()..].trim_start().starts_with(':'))
                .map(|(_, name)| name),
        );
    }

    let mut found = Vec::new();
    for (source, file) in &files {
        let css = is_css(file);
        let theme = file.file_name().is_some_and(|n| n == THEME_FILE);
        for (number, line) in source.lines().enumerate() {
            let mut report = |rule, subject: &str| {
                found.push(Finding {
                    file: file.clone(),
                    line: number + 1,
                    rule,
                    subject: subject.to_owned(),
                });
            };
            if !css && line.trim_start().starts_with("//") {
                continue;
            }
            for (at, token) in words(line, "--cn-") {
                if line[..at].ends_with("var(")
                    && !line[at + token.len()..].trim_start().starts_with(',')
                    && !tokens.contains(token)
                {
                    report(Rule::UnknownToken, token);
                }
            }
            if css {
                if !theme && let Some(colour) = colour(line) {
                    report(Rule::RawColour, colour);
                }
                continue;
            }
            for (_, class) in words(line, "cn-") {
                if !classes.contains(class) {
                    let rule = if class.ends_with('-') {
                        Rule::BuiltClass
                    } else {
                        Rule::UnknownClass
                    };
                    report(rule, class);
                }
            }
        }
    }
    Ok(found)
}

/// Every `.rs` and `.css` file under `dir`, sorted: what [`app`] reads.
///
/// # Errors
/// If a directory cannot be read.
pub fn sources(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "rs" || e == "css") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The first hex or functional colour in a line of CSS or a `style` value.
#[must_use]
pub fn colour(line: &str) -> Option<&str> {
    for function in ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("] {
        if line.contains(function) {
            return Some(function);
        }
    }
    line.match_indices('#').find_map(|(at, _)| {
        let digits = line[at + 1..]
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(line.len() - at - 1);
        // `#id` selectors are followed by more of a name.
        let ends = line[at + 1 + digits..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        (matches!(digits, 3 | 4 | 6 | 8) && ends).then(|| &line[at..=at + digits])
    })
}

/// Every word in `text` that starts with `prefix`, with its byte position.
fn words<'a>(text: &'a str, prefix: &'a str) -> impl Iterator<Item = (usize, &'a str)> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    text.match_indices(prefix).filter_map(move |(at, _)| {
        if text[..at].chars().next_back().is_some_and(is_name) {
            return None;
        }
        let rest = &text[at..];
        let end = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
        Some((at, &rest[..end]))
    })
}
