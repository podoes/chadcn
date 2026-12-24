# Architecture

`chadcn` is a library crate: TODO: describe chadcn

## Layout

| Path | Role |
|---|---|
| `src/lib.rs` | Crate docs (with a doctest), public API, unit tests in `mod test`. |
| `tests/api.rs` | Integration tests that use only the public API. |
| `examples/basic.rs` | Runnable usage example: `cargo run --example basic`. |

When `src/lib.rs` grows, split by primary item (`src/foo.rs` for `Foo`) and keep `lib.rs` to `mod` declarations, re-exports and crate docs (see `docs/rust-style.md`).

## Run

```sh
cargo test                      # unit, integration and doc tests
cargo doc --no-deps --open
check                           # the full gate (scripts/check.sh)
```

## Where to add things

- **New public item:** document it (`missing_docs`), add `# Errors` / `# Panics` sections, add a doctest when the usage is not obvious, and a test in `tests/api.rs`.
- **Public struct/enum:** `#[non_exhaustive]` or private fields (`exhaustive_enums`, `exhaustive_structs` are on). Allow per type only with a written reason.
- **New dependency:** `cargo add`, then `cargo deny check`. Keep the list short; every dependency is part of your users' build.

## Semver

- Pre-1.0 (`0.y.z`): a breaking change bumps `y`; additions and fixes bump `z`.
- From 1.0: breaking changes bump the major number. Removing or changing a public item, adding a variant to an exhaustive enum, adding a required trait method, tightening a bound, raising MSRV and removing `const` from a public `const fn` are all breaking.
- Public types of dependencies are part of your API. Re-exporting one ties your semver to theirs.
- Check with `cargo semver-checks` before releasing.

## MSRV

`rust-version` in `Cargo.toml` is the minimum supported Rust version (currently `1.99`). Raising it is a breaking change before 1.0 only if documented; after 1.0 treat it as a minor bump and say so in the commit that raises it. `check` runs on the pinned toolchain in `rust-toolchain.toml`.

## Errors

- One public `Error` enum with `thiserror`, `#[non_exhaustive]`, lowercase messages without a trailing period.
- Keep the cause chain with `#[source]`; do not copy the cause into the message.
- No `unwrap()`, no `anyhow` in the public API. Panic only for caller bugs, and document it under `# Panics`.
- Every fallible function documents its failures under `# Errors`.

## Docs

- `//!` crate docs hold a runnable doctest; use `?` with a hidden `# Ok::<(), Error>(())` tail.
- `#![cfg_attr(docsrs, feature(doc_cfg))]` lets you mark feature-gated items with `#[cfg_attr(docsrs, doc(cfg(feature = "...")))]`. Build with `RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc`; docs.rs does it for you.
- `check` builds docs with `-D warnings`, so broken intra-doc links fail the gate.

## Workflow

Gate: `check`.
