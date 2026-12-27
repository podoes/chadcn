# Architecture

chadcn is a component library for maud applications. An application uses the components
from the library and ejects the ones it wants to change: their source is copied into it,
as shadcn/ui does, and call sites stay as they are. Why it is built like this:
[design.md](design.md).

## Layout

| Path | Role |
|---|---|
| `crates/chadcn` | Runtime an app never copies: `Attrs`, `Attributes`, `Tag`, `Label`, `Id`, `Icon`, `Bundle`, `check`. |
| `crates/components/src/<group>/<name>/` | One component: `<name>.rs`, `.css`, `.js` and `examples.rs`. |
| `crates/components/build.rs` | Finds the components and writes `src/all.rs` and `examples/gallery/all.rs`. |
| `crates/components/themes` | Themes: tokens only. |
| `crates/components/tests` | Rendered HTML and contrast. |
| `crates/components/examples/gallery` | The components' site, and every state on its own for tests. |
| `crates/registry` | Catalog, descriptions, eject and update, find, check, docs, MCP; the `chadcn` binary. |
| `crates/look` | The headless browser behind `chadcn look`: a small DevTools client and the audit. |

## Run

```sh
cargo run --example gallery             # http://127.0.0.1:4600, PORT overrides
cargo run -p chadcn-registry -- list
check                                   # the full gate
```

## The site

The gallery has a front page and a page for each component at `/components/<name>`:
previews that work, their code, when to use it, accessibility and every method. None of it
is written for the site. The text and the tables come from the component's module docs, and
an example's code is cut out of `examples.rs`, so it is the code that draws the preview. A
new component gets its page from its folder.

States that show a component under strain (`focus`, `long`, `edges`, …) are linked under
"Also tested"; `is_strain` in `site.rs` names them. The first state in `STATES` is the
preview at the top of the page, so put the most typical one first.

## Check

`chadcn check [--json] [--fix] [dir]` runs the class and token rules of `chadcn::check`
(the ones your app's test runs) and reads each `html!` for raw elements, missing names and
second main actions. An element that takes `cn-` classes is left alone, which is the way
to write what a component cannot. A new element a component covers goes in
`catalog::covering`.

## Look

```sh
cargo run --example gallery &
chadcn look button --theme warm-dark                 # a gallery component
chadcn look snippet.html --width 390                 # a fragment with your app's styles
chadcn look http://127.0.0.1:3000/ --compare old.png
```

The rules are in `crates/look/src/audit.js`. Contrast is WCAG AA, a target must be
24×24px (an inline link in a sentence excepted), and focus order is what `Tab` does. The
test `look_has_no_findings_on_any_state` runs every gallery address through it, so a new
state is checked too.

## Approved pictures

The rules above cannot tell that something looks wrong. So
`crates/components/tests/approved` holds a picture of every state that the owner has
approved: neutral light on a phone and on a desktop, and warm dark on a desktop. The test
`every_state_looks_as_approved` fails when a state is new or no longer looks like its
picture.

```sh
cargo test -p chadcn-components --example gallery every_state_looks_as_approved
```

After a change to a component:

1. Run the test. It writes the new pictures, and a `-diff.png` with the changed pixels in
   magenta, to `target/approval`.
2. Open each picture it names. Fix what looks wrong.
3. Show the owner the old and the new picture of each change.
4. Only when the owner says yes, run `scripts/approve.sh <component>...` and commit the
   pictures with the change.

An agent never approves its own pictures. The pictures are taken with Chromium 159; another
version may draw text differently and need a new approval.

## MCP and docs

`chadcn mcp` speaks JSON-RPC over stdio for the app it starts in; paths must stay inside
it and addresses must be `http` or `https`. Its `eject` refuses when a file it would write is
outside, through `..` or a symlink. `chadcn docs --llm` prints the
components. Both, and `find` and `describe`, read the app's copy of an ejected component and
the library's of the others, through `docs::all`.

## Add a component

Add a folder `crates/components/src/<group>/<name>/`; the group is a folder such as
`forms`, `overlays`, `display` or `navigation`, and is not part of the import path. No
list names it: the next build finds it and rewrites `src/all.rs`, which you commit; `check`
fails when a build changes the tree.

1. `<name>.rs`, `<name>.css` and, if unavoidable, `<name>.js`. Module docs: a first line
   saying what it is, `## Use when`, `## Use instead`, `## Accessibility`, `## Examples`
   with two doc tests.
2. A builder struct per element. Required values are `new` arguments; `Label` for
   accessible names. Implement `Attributes` and `Render`, mark the type `#[must_use]`, put
   `data-ui="<name>"` on the root. Setters two types share go in a `macro_rules!` without
   arguments in the same file, so a copy holds them and the description reader sees them.
3. A copy must work beside the library: import siblings as `use super::<name>`, use no
   `pub(crate)` item, and put a type other components take as an argument in `chadcn`.
   A test checks the last two.
4. Classes start with `cn-<name>`; colours, corners and type come from tokens. Cover
   `forced-colors`; `base.css` already handles reduced motion.
5. `examples.rs`: `pub(crate) const STATES: &[Example]`, the gallery's states. They need
   approved pictures, see above.
6. Tests in `tests/render.rs`, including the escaping test.

## Theme

Edit `ui/theme.css` in your app, or add a file to `crates/components/themes` and to
`catalog::THEMES`, then add it to the contrast test. Keep one token per line as
`--cn-name: light-dark(#light, #dark);`.

## Start in an application

```sh
cargo install --path crates/registry      # the `chadcn` command
cd my-app
chadcn init --theme warm                  # or neutral
```

Add `chadcn`, `chadcn-components` and `maud` to `Cargo.toml` and declare `mod ui;`. Serve
`ui::ASSETS.css` and `ui::ASSETS.js` (put `ui::ASSETS.version` in their URLs) and render:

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

In an app the path is `crate::ui::button`, before and after ejecting.

## Change a component in your app

```sh
chadcn find delete confirm   # the component, its file and line, and whether you ejected it
chadcn eject button          # src/ui/button/; `ui::button` is now your copy
chadcn diff                  # your changes, and newer ones in the registry
chadcn update                # merge the newer ones into your copies
chadcn remove button         # back to the library's; `--force` drops your changes
```

A library component that uses an ejected one (`dialog` draws its buttons with `button`)
keeps using the library's Rust code. Your style changes reach it, your Rust changes do
not. `eject` names those components, and `--with-users` copies them too.

Install the `chadcn` command from the same version as the library your app depends on:
it copies its own sources.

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
updates the library, and for an ejected component when it runs `chadcn update`.

## MSRV

`rust-version` in `Cargo.toml` is the minimum supported Rust version (currently `1.94`), which an app and
its copied components compile on. The development toolchain is pinned in `rust-toolchain.toml`.

## Errors

One error enum per crate with `thiserror`, lowercase messages that say what to do, causes
kept with `#[source]`. Components panic only for caller bugs.

## Workflow

Gate: `check`.
