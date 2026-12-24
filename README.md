# chadcn

Components you own, for Rust applications that render on the server: [maud] templates,
plain CSS with tokens, native platform features first, and as little script as possible.
In the way of shadcn/ui, a command copies each component into your application.

```rust,ignore
(Input::new(Label("Email"), "email").kind(InputKind::Email).required().flag("data-bind:email"))
(Button::new("Invite").variant(Variant::Primary).submit())
```

In phase 1: button, icon button, field family, checkbox, switch, radio cards, dialog,
menu, tabs, card, badge, table, toast, empty state, tooltip and icons, with a neutral and
a warm theme, light and dark.

## Start

```sh
cargo install --path crates/registry
cd my-app && chadcn init && chadcn add button field
cargo run --example gallery        # in this repository: every component and state
```

- How to use, theme, extend and migrate a page: [docs/architecture.md](docs/architecture.md).
- Why it is built this way, and what tools can rely on: [docs/design.md](docs/design.md).
- Style rules: [docs/rust-style.md](docs/rust-style.md).

## Develop

With Nix, `direnv allow` (or `devenv shell`) gives you the pinned Rust toolchain, the tools
and the git hooks. Without Nix, install the toolchain from `rust-toolchain.toml`,
`cargo-deny`, `cargo-nextest`, `shellcheck`, `typos`, and for releases `git-cliff` and
`cargo-edit`.

```sh
check fast                    # fmt check + cargo check
check                         # full gate, once before handing work back
scripts/release.sh --dry-run  # next version and its changelog
```

## License

MIT, see [LICENSE](LICENSE). Components copied into your application are yours to change,
under the same licence.

The icon paths are from Lucide (ISC, some from Feather, MIT). The gallery ships Inter,
Sora and JetBrains Mono under the SIL Open Font License, see
`crates/components/examples/gallery/fonts/LICENSE-OFL.txt`.

[maud]: https://maud.lambda.xyz
