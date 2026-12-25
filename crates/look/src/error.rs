use std::path::PathBuf;

/// What can go wrong. Every message says what to do next.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// There is no Chromium to drive.
    #[error("no Chromium found ({0}); install chromium or pass --browser <path>")]
    NoBrowser(String),
    /// The browser could not be started or spoken to.
    #[error("cannot run the browser")]
    Start(#[source] std::io::Error),
    /// The browser stopped answering.
    #[error("the browser did not answer; it wrote:\n{0}")]
    Silent(String),
    /// The browser refused a command.
    #[error("the browser refused {method}: {message}")]
    Protocol {
        /// The protocol method.
        method: String,
        /// What it said.
        message: String,
    },
    /// A script in the page threw.
    #[error("a script failed in the page: {0}")]
    Script(String),
    /// A cookie cannot be used. The text never has its value.
    #[error("cannot use the cookie: {0}")]
    Cookie(String),
    /// The page could not be loaded.
    #[error("cannot load {url}: {reason}")]
    Load {
        /// The address.
        url: String,
        /// What the browser said.
        reason: String,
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
}
