# Architecture

chadcn is a component library for maud applications, in the way of shadcn/ui: a command
copies components into your application, which then owns them. Why it is built like this:
[design.md](design.md).

## Layout

| Path | Role |
|---|---|
| `crates/chadcn` | Runtime: `Attrs`, `Attributes`, `Tag`, `Label`, `Id`, `check`, `js_string`, `fingerprint`. |
| `crates/components/src` | One `.rs` per component, with its `.css` and `.js` beside it. |
| `crates/components/themes` | Themes: tokens only. |
| `crates/components/tests` | Rendered HTML and contrast. Not copied into apps. |
| `crates/components/examples/gallery` | Every component in every state. |
| `crates/registry` | Catalog, descriptions, install and update, check; the `chadcn` binary. |

## Run

```sh
cargo run --example gallery             # http://127.0.0.1:4600, PORT overrides
cargo run -p chadcn-registry -- list
check                                   # the full gate
```

## Add a component

1. `crates/components/src/<name>.rs`, `<name>.css` and, if unavoidable, `<name>.js`.
   Module docs: a first line saying what it is, `## Use when`, `## Use instead`,
   `## Accessibility`, `## Examples` with two doc tests.
2. A builder struct per element. Required values are `new` arguments; `Label` for
   accessible names. Implement `Attributes` and `Render`, mark the type `#[must_use]`, put
   `data-ui="<name>"` on the root. Write public methods out, not through a macro: the
   description is read from the source.
3. Classes start with `cn-<name>`; colours, corners and type come from tokens. Cover
   `forced-colors`; `base.css` already handles reduced motion.
4. `pub mod` in `src/lib.rs`, an entry in `catalog::COMPONENTS`, states in
   `examples/gallery/states.rs`, its files in the gallery's `COMPONENT_CSS` and `SCRIPT`.
5. Tests in `tests/render.rs`, including the escaping test.

## Theme

Edit `ui/theme.css` in your app, or add a file to `crates/components/themes` and to
`catalog::THEMES`, then add it to the contrast test. Keep one token per line as
`--cn-name: light-dark(#light, #dark);`.

## Start in an application

```sh
cargo install --path crates/registry      # the `chadcn` command
cd my-app
chadcn init --theme warm                  # or neutral
chadcn add button field dialog table
```

Add `chadcn` and `maud` to `Cargo.toml`, declare `mod ui;`, serve `ui::CSS` and `ui::JS`
(put `ui::VERSION` in their URLs) and render:

```rust
use chadcn::Attributes; // `attr`, `flag` and `class`
use chadcn_components::button::{Button, Variant};
use maud::{Markup, html};

fn actions() -> Markup {
    html! {
        (Button::new("Deploy").variant(Variant::Primary)
            .attr("data-on:click", "@post('/deploy')"))
    }
}
# assert!(actions().into_string().contains("cn-button-primary"));
```

In an app the path is `crate::ui::button`.

## Move a podkit page over

podkit's password card, its form today (`pages/account_security.rs`):

```rust,ignore
form class="flex flex-col gap-4" "data-on:submit"=(submit) {
    div class="ui-field-group" {
        label class=(LABEL) for="pw-current" { "Current password" }
        input id="pw-current" class=(INPUT) type="password" autocomplete="current-password" required "data-bind:cur";
    }
    div class="ui-field-group" {
        label class=(LABEL) for="pw-new" { "New password" }
        input id="pw-new" class=(INPUT) type="password" autocomplete="new-password" required minlength="8" "data-bind:npw";
        p class="ui-hint" { "At least 8 characters. A passphrase works well." }
    }
    (form_error())
    div class="flex justify-end" {
        button type="submit" class=(BUTTON) "data-indicator:_busy" "data-attr:disabled"="$_busy" { "Change password" }
    }
}
```

With chadcn:

```rust
use chadcn::{Attributes, Label};
use chadcn_components::button::{Button, Variant};
use chadcn_components::field::PasswordField;
use maud::{Markup, html};

fn password_form(submit: &str) -> Markup {
    html! {
        form class="stack" data-on:submit=(submit) {
            (PasswordField::new(Label("Current password"), "pw-current")
                .required().flag("data-bind:cur"))
            (PasswordField::new(Label("New password"), "pw-new")
                .new_password().required().attr("minlength", 8).flag("data-bind:npw")
                .help("At least 8 characters. A passphrase works well."))
            (Button::new("Change password").variant(Variant::Primary).submit()
                .flag("data-indicator:_busy").attr("data-attr:disabled", "$_busy"))
        }
    }
}
# let html = password_form("@post('/password')").into_string();
# assert!(html.contains("aria-describedby=\"pw-new-help\""));
```

The hint is now tied to its input, and both fields gain a reveal button. The layout class
and `form_error` stay the app's own. Move one page at a time: `cn-` classes do not collide
with `ui-` ones, but the two token sets live side by side until the last page.

## Semver

The runtime crate follows semver. Components do not: an app gets a new version when it
runs `chadcn update`.

## MSRV

`rust-version` in `Cargo.toml` is the minimum supported Rust version (currently `1.94`), which an app and
its copied components compile on. The development toolchain is pinned in `rust-toolchain.toml`.

## Errors

One error enum per crate with `thiserror`, lowercase messages that say what to do, causes
kept with `#[source]`. Components panic only for caller bugs.

## Workflow

Gate: `check`.
