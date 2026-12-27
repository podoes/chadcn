# chadcn

Components for Rust applications that render on the server: [maud] templates, plain CSS
with tokens, native platform features first, and as little script as possible. An
application uses them from the library, and copies one (`chadcn eject`) to change it.

```rust,ignore
(Input::new(Label("Email"), "email").kind(InputKind::Email).required().flag("data-bind:email"))
(Button::new("Invite").variant(Variant::Primary).submit())
```

So far: button, icon button, field family, search field, slider, stepper, file drop, date
input and day picker, date range, schedule field, multi-select, one-time code, checkbox, checkbox group, permission grid, switch, radio cards, segmented control, dialog, drawer, popover, menu,
tabs, card, badge, table, data table, list item, toast, empty state, tooltip and icons, with a neutral and a warm
theme, light and dark.

## Start

```sh
cargo install --path crates/registry
cd my-app && chadcn init          # then `use ui::button::Button;`
chadcn find delete confirm        # which component, in which file
chadcn eject button               # own its source; call sites stay as they are
chadcn remove button             # back to the library's version
cargo run --example gallery        # in this repository: a page for each component
```

## Tools for you and your agent

`cargo install --path crates/registry` gives one `chadcn` command. Text commands take
`--json`. `look` needs Chromium or Chrome on `PATH`, or `--browser <path>`.

**Check the sources.** Markup a component covers, unknown classes and tokens, colours
written by hand, missing accessible names, two main actions in one view.

```text
$ chadcn check
src/page.rs:12: raw-element: a `button` written by hand; `Button` covers it; fix: use `ui::button::Button` (`chadcn describe button`)
```

`--fix` changes only what cannot alter the page: a colour that your theme gives to exactly
one token, in light and dark, becomes that token.

**Look at the page.** A URL, an `.html` file or fragment (shown with your app's styles), or
a component of the gallery. Exit code 1 when there are findings.

```text
$ chadcn look http://127.0.0.1:3000/apps --width 390
390px: 2 findings
  horizontal-overflow: #deploys: ends at x=520 in a 390px window (520px wide), so the page scrolls sideways by 130px; fix: let it shrink or wrap: ...
  low-contrast: p.hint (card): "Last run" is #bbbbbb on #fafafa: 1.83:1, and 14px text needs 4.5:1; fix: ...
screenshot: /tmp/chadcn-shots/apps-390.png
focus order: ...
tree: ...
```

`--compare before.png` shows what changed against an earlier screenshot or a design frame.
It names the areas, and writes a picture with the changed pixels in magenta.

`--cookie session=…` (repeatable) looks at a page behind a sign-in. The value goes only to
the host that is looked at and is never printed.

**Short docs for an agent's context.** Every component, read from your app's copy where you
ejected one, so your changes are in it. Printed only; nothing is written into your project.

```sh
chadcn docs --llm
```

**MCP server.** `chadcn mcp` serves `search`, `describe`, `tokens`, `eject`, `check`
and `look` over stdio for the app in the directory it starts in. To use it, add this to your
own MCP configuration:

```json
{ "mcpServers": { "chadcn": { "command": "chadcn", "args": ["mcp"] } } }
```

- How to use, theme, extend and migrate a page: [docs/architecture.md](docs/architecture.md).
- Why it is built this way, and what tools can rely on: [docs/design.md](docs/design.md).
- Style rules: [docs/rust-style.md](docs/rust-style.md).

## Develop

With Nix, `direnv allow` (or `devenv shell`) gives you the pinned Rust toolchain, the tools
and the git hooks. Without Nix, install the toolchain from `rust-toolchain.toml`,
`cargo-deny`, `cargo-nextest`, `shellcheck`, `typos`, and for releases `git-cliff` and
`cargo-edit`. The tests also need Chromium or Chrome (`CHADCN_BROWSER` names another one).

```sh
check fast                    # fmt check + cargo check
check                         # full gate, once before handing work back
scripts/release.sh --dry-run  # next version and its changelog
```

## License

MIT, see [LICENSE](LICENSE). Components ejected into your application are yours to change,
under the same licence.

The icon paths are from Lucide (ISC, some from Feather, MIT). The gallery ships Inter,
Sora and JetBrains Mono under the SIL Open Font License, see
`crates/components/examples/gallery/fonts/LICENSE-OFL.txt`.

[maud]: https://maud.lambda.xyz
