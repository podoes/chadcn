//! Opens a page in a headless Chromium and says what is wrong with it.

mod base64;
mod browser;
mod error;

pub use browser::{Key, Page, find};
pub use error::Error;
