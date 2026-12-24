//! Integration tests: only the public API.

use chadcn::{Error, Version, parse_version};

#[test]
fn round_trips_through_display() {
    let version = parse_version("3.1.4").expect("valid version");
    assert_eq!(
        version
            .to_string()
            .parse::<Version>()
            .expect("valid version"),
        version
    );
    assert_eq!(
        (version.major(), version.minor(), version.patch()),
        (3, 1, 4)
    );
}

#[test]
fn errors_are_reported() {
    let err = parse_version("nope").expect_err("not a version");
    assert!(matches!(err, Error::Format(_)));
}
