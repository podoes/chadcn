//! A cookie for a look. Its value is a secret: nothing here prints it.

use std::fmt;
use std::str::FromStr;

use crate::Error;

/// A cookie, from `name=value`.
#[derive(Clone)]
pub struct Cookie {
    pub(crate) name: String,
    pub(crate) value: String,
}

impl FromStr for Cookie {
    type Err = Error;

    fn from_str(pair: &str) -> Result<Self, Error> {
        match pair.split_once('=') {
            Some((name, value)) if !name.is_empty() => Ok(Self {
                name: name.to_owned(),
                value: value.to_owned(),
            }),
            // What was given may be the value alone, so it is not quoted.
            _ => Err(Error::Cookie("write it as name=value".to_owned())),
        }
    }
}

impl fmt::Debug for Cookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cookie({}=…)", self.name)
    }
}
