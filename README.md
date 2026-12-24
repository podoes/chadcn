# chadcn

TODO: describe chadcn

## Setup

With Nix, `direnv allow` (or `devenv shell`) gives you the pinned Rust toolchain, the tools and the git hooks.
Without Nix, install the toolchain from `rust-toolchain.toml`, `cargo-deny`, `cargo-nextest`, `shellcheck`, `typos`, and for releases `git-cliff` and `cargo-edit`.

```sh
check fast                    # fmt check + cargo check, quick tier (scripts/check.sh fast)
check                         # full gate: fmt, clippy, nextest, doctests, docs, cargo-deny, shellcheck, typos; once before hand-back
scripts/release.sh --dry-run  # next version and its changelog, from Conventional Commits
scripts/release.sh            # bump version, regenerate CHANGELOG.md with git-cliff, commit, tag
```

## Layout of the docs

- [`docs/architecture.md`](docs/architecture.md): code layout and where to add things.
- [`docs/rust-style.md`](docs/rust-style.md): style rules and which lint enforces each.

## License

No license is included. Add a `LICENSE` file and set `license` in `Cargo.toml`.
