use std::path::PathBuf;

/// What can go wrong. Every message says what to do next.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No component has this name.
    #[error("there is no component `{0}`; `chadcn list` shows the names")]
    UnknownComponent(String),
    /// The component to remove was not ejected.
    #[error("`{0}` is not ejected here; the app already uses the library's")]
    NotEjected(String),
    /// A copy to remove has edits.
    #[error("{} was changed; `chadcn diff` shows how. Add --force to delete the changes", .0.display())]
    Changed(PathBuf),
    /// A copy of a component the library dropped cannot go back to it.
    #[error("the registry no longer has `{0}`; add --force to delete the copy")]
    Gone(String),
    /// No theme has this name.
    #[error("there is no theme `{name}`; use one of {themes}")]
    UnknownTheme {
        /// What was asked for.
        name: String,
        /// The themes there are.
        themes: String,
    },
    /// The application has no `chadcn.json`.
    #[error("{} has no chadcn.json; run `chadcn init` there first", .0.display())]
    NotInitialised(PathBuf),
    /// `init` would overwrite a setup.
    #[error("{} already exists; this app is initialised", .0.display())]
    AlreadyInitialised(PathBuf),
    /// A file is in the way of an install.
    #[error("{} exists and was not put there by chadcn; move it away and run again", .0.display())]
    Occupied(PathBuf),
    /// `chadcn.json` cannot be read.
    #[error("{} is not a valid chadcn.json", path.display())]
    Config {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: serde_json::Error,
    },
    /// A component's source cannot be described.
    #[error("component `{component}`: {problem}")]
    Source {
        /// The component.
        component: &'static str,
        /// What is missing or wrong.
        problem: String,
    },
    /// Reading or writing a file failed.
    #[error("cannot access {}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: std::io::Error,
    },
    /// A request that cannot be understood.
    #[error("{0}")]
    BadRequest(String),
    /// Looking at a page failed.
    #[error(transparent)]
    Look(#[from] chadcn_look::Error),
    /// `git` is needed to compare and merge and could not be run.
    #[error("cannot run git, which `chadcn diff` and `chadcn update` use")]
    Git(#[source] std::io::Error),
    /// `git merge-file` failed, so nothing was changed.
    #[error("cannot merge {}; nothing was changed ({reason})", path.display())]
    Merge {
        /// The app's file.
        path: PathBuf,
        /// What `git` said.
        reason: String,
    },
}
