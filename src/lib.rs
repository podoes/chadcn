//! TODO: describe chadcn
//!
//! The example API parses `MAJOR.MINOR.PATCH` versions. Replace it with the real one.
//!
//! # Examples
//!
//! ```
//! use chadcn::{parse_version, Version};
//!
//! let version = parse_version("1.2.3")?;
//! assert_eq!(version, Version::new(1, 2, 3));
//! assert_eq!(version.to_string(), "1.2.3");
//! # Ok::<(), chadcn::Error>(())
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]

use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

use thiserror::Error;

/// Errors returned by this crate.
///
/// Marked `#[non_exhaustive]`: new variants are not a breaking change, so keep a `_` arm
/// when matching.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum Error {
    /// The input did not have exactly three dot-separated parts.
    #[error("expected MAJOR.MINOR.PATCH, got {0:?}")]
    Format(Box<str>),
    /// A part was not a valid number.
    #[error("invalid {part} number in {input:?}")]
    Number {
        /// Which part failed.
        part: Part,
        /// The whole input.
        input: Box<str>,
        /// The underlying parse failure.
        #[source]
        source: ParseIntError,
    },
}
// 24: Number is Box<str> (16) + Part (1) + ParseIntError (1 byte kind), padded to 8; the tag hides in Part's spare values.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Error>() == 24);

/// Which of the three version numbers failed to parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Part {
    /// The major number.
    Major,
    /// The minor number.
    Minor,
    /// The patch number.
    Patch,
}
// 1: three dataless variants fit in one byte, and the spare byte values are a niche.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Part>() == 1);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Option<Part>>() == std::mem::size_of::<Part>());

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Patch => "patch",
        })
    }
}

/// A `MAJOR.MINOR.PATCH` version.
///
/// Fields are private so the type can grow without breaking callers; use the accessors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}
// 24: three u64 with no spare bit patterns (0 is a valid component), so no niche and Option<Version> grows to 32.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Version>() == 24);

impl Version {
    /// Creates a version from its parts.
    #[must_use]
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// The major number.
    #[must_use]
    pub const fn major(&self) -> u64 {
        self.major
    }

    /// The minor number.
    #[must_use]
    pub const fn minor(&self) -> u64 {
        self.minor
    }

    /// The patch number.
    #[must_use]
    pub const fn patch(&self) -> u64 {
        self.patch
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for Version {
    type Err = Error;

    fn from_str(input: &str) -> Result<Self, Error> {
        let mut parts = input.split('.');
        let (Some(major), Some(minor), Some(patch), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(Error::Format(input.into()));
        };
        let number = |part: Part, text: &str| {
            text.parse::<u64>().map_err(|source| Error::Number {
                part,
                input: input.into(),
                source,
            })
        };
        Ok(Self::new(
            number(Part::Major, major)?,
            number(Part::Minor, minor)?,
            number(Part::Patch, patch)?,
        ))
    }
}

/// Parses a `MAJOR.MINOR.PATCH` version.
///
/// # Errors
///
/// Returns [`Error::Format`] unless the input has exactly three dot-separated parts, and
/// [`Error::Number`] if a part is not an unsigned integer.
pub fn parse_version(input: &str) -> Result<Version, Error> {
    input.parse()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parses_valid_version() {
        assert_eq!(
            parse_version("0.10.200").expect("valid"),
            Version::new(0, 10, 200)
        );
    }

    #[test]
    fn rejects_wrong_shape() {
        for input in ["", "1", "1.2", "1.2.3.4"] {
            assert!(
                matches!(parse_version(input), Err(Error::Format(_))),
                "{input:?}"
            );
        }
    }

    #[test]
    fn rejects_non_numbers() {
        let err = parse_version("1.x.3").expect_err("minor is not a number");
        assert!(matches!(
            err,
            Error::Number {
                part: Part::Minor,
                ..
            }
        ));
        assert_eq!(err.to_string(), "invalid minor number in \"1.x.3\"");
    }

    #[test]
    fn orders_numerically() {
        assert!(Version::new(1, 10, 0) > Version::new(1, 9, 9));
    }
}
