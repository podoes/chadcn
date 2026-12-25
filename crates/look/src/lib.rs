//! Opens a page in a headless Chromium and says what is wrong with it: a screenshot, and
//! text that names each problem by selector and component, with numbers and a likely fix.
//!
//! ```no_run
//! use chadcn_look::{Options, Page, find, inspect};
//!
//! let mut page = Page::open(&find(None)?)?;
//! let report = inspect(&mut page, "http://127.0.0.1:4600/c/button", &Options::default())?;
//! assert!(!report.has_findings(), "{}", report.to_text(false));
//! # Ok::<(), chadcn_look::Error>(())
//! ```

mod base64;
mod browser;
mod cookie;
mod error;
mod inspect;
mod report;

pub use browser::{Key, Page, find};
pub use cookie::Cookie;
pub use error::Error;
pub use inspect::{Options, Scheme, inspect, png_width};
pub use report::{Difference, Finding, Region, Report, View};
