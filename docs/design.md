# Design

Decisions of phase 1, with the reasons and what was measured. The benchmarks ran on one
x86_64 Linux machine with the pinned toolchain (1.99), release profile, one codegen unit.

## Component API: builder structs that implement `maud::Render`

Three prototypes rendered the same five components (button, field with error, dialog,
table, dropdown menu). They are in the history at the commit "add the three API prototypes
and their benchmark" (`prototypes/`) and were deleted after this choice.

| | Builders (chosen) | Props structs | Macros |
|---|---|---|---|
| Call | `Field::new(Label("Email"), "email").error(e).flag("data-bind:email")` | `field(out, &FieldProps { label: "Email", name: "email", error: e, attrs, ..Default::default() })` | `field!(label: "Email", name: "email", value: v, error: e, "data-bind:email")` |
| Time for the five | 579 ns | 568 ns | 171 ns |
| Allocations | 20 | 22 | 6 |
| Code added to `.text` | 9.6 kB | 8.6 kB | 2.7 kB |
| Forwarding | any attribute, escaped | any attribute, built in a separate variable first | only what the macro splices; a second `class` is silently emitted twice |
| Swapped arguments | do not compile | compile | do not compile |
| Missing label | does not compile | compiles, renders an empty `<label>` | does not compile |
| rustdoc | every method with its doc | every field, no constructor | one opaque pattern per macro |

Time is the best of 7 runs of 20 000 pages. The `empty` baseline binary was 10 ns.

Errors for a missing or swapped label:

- Builders: ``error[E0308]: mismatched types … expected `Label<'_>`, found `&str` ``, with
  ``help: try wrapping the expression in `chadcn::Label` ``.
- Props: no error. The page rendered `<label for="Email">email</label>`.
- Macros: ``error: no rules expected `name` `` pointing at the macro's pattern.

Macros are fastest. The builders cost 0.4 µs more for five components, which is small next
to any page that reads a database. They win on what the library is for: a mistake does not
compile and says what to write. Props structs cannot require a field and keep defaults.

What makes the builders work:

- **Required things are constructor arguments**, with their own types where two could be
  swapped: `Label`, `Id`. An icon button, a field, a table and a menu cannot exist without
  an accessible name. `PasswordField` has no `value` method, so a secret cannot be echoed.
- **Forwarding.** maud cannot splice attributes into an element. The element that takes
  them is opened with `chadcn::Tag`, and `chadcn::Attrs` holds the caller's. Names are
  `&'static str`, so request data cannot become an attribute name. Values are escaped when
  added. No extra attributes means no allocation. In debug builds, setting an attribute
  the component already sets panics and says so.
- `attr`, `flag` and `class` come from the `Attributes` trait, so a file that uses them
  imports it; the compiler says which line to add.
- A method cannot take a run time attribute name such as `data-bind:{key}`. Write that
  element with maud and the component's classes.

## Distribution: a library, and eject

An app's `ui/mod.rs`, written by `chadcn`, re-exports `chadcn-components`. `chadcn eject
button` copies the component's folder beside it and declares `pub mod button;`. A local
item shadows a glob import, so `ui::button::Button` means the copy from then on and no
call site changes. rust-analyzer follows both.

There is no `add`: the one reason to copy a component is to change it.

**The limit.** The library is compiled before the app, so its `dialog` keeps the library's
`button` after the app ejects `button`. A design without this would compile every
component inside the app (source included by a macro), which gives up the library. So
`eject` names the components that use the ejected one and `--with-users` takes them. The
classes are shared, so style changes reach everything.

**Types two components share** must be one type, or a call site stops compiling after an
eject. `Icon` is therefore in `chadcn`, the field's `Frame` is public, and a test refuses
a public signature that names another component's type.

**CSS and JS.** `ui::ASSETS` joins the theme, the library's parts and the app's own; an
own part takes the place of the library's part of the same name. All styles are served,
used or not (64 kB, 11 kB gzipped): Rust cannot say which components an app uses, so
leaving some out needs a list in the app that fails silently when it is incomplete.

**Fixes after you changed your copy.** `chadcn.json` records the hash of each file as
ejected and `.chadcn/base/` keeps that text (commit both). `chadcn diff` shows your
changes and the registry's since then. `chadcn update` replaces untouched files and runs
`git merge-file` on edited ones; what cannot merge gets conflict markers and exit code 1.
`git` is the only external tool.
It also installs files a component gained and deletes files it lost, unless you edited
them.

## Forms that talk to the server

`SaveBar` and `ConfirmDialog` need to know that their request runs and what the server
said. Datastar reports both on `document` with the element that sent the request, so
`base.js` hands the events to that element's form. No signal names are shared: the save
bar keeps its snapshot on its own element, and each form is a scope of its own. The first
version this replaces (podkit's) took a scope name, and two bars with one name shared a
snapshot. The server answers with the signal `_cnOk` or `_cnError`.

The browser tests load Datastar 1.0.5 from `crates/components/tests/datastar`; the library
does not ship it.

## One folder per component, found by a build script

| Crate | Holds |
|---|---|
| `crates/chadcn` | the runtime an app depends on; needs only `maud` |
| `crates/components` | the components an app uses, themes, tests, gallery |
| `crates/registry` | the catalog, descriptions, eject and update, find, the check, docs, MCP; the `chadcn` binary |
| `crates/look` | the headless browser behind `chadcn look` |

An app compiles none of the last two: the tools run from the installed binary.

| Way | Adding a component | rustfmt | rust-analyzer |
|---|---|---|---|
| Build script, modules in `OUT_DIR` | a folder | skips the files | follows |
| Proc macro that lists a directory | a folder, and a crate to write | skips the files | follows |
| Checked in list with a test | a folder and a line | follows | follows |
| Build script that writes the checked in list (chosen) | a folder | follows | follows |

The build script writes `src/all.rs` and the gallery's `all.rs`, only when they change.
Writing into the source tree is unusual; it is what keeps the modules ordinary files to
every tool. The catalog and the gallery read the same lists.

## Shared setters: `macro_rules!`, not an attribute macro

Both were written for `button` and `field` (history: "prototype #[component]").

| | `macro_rules!` in the file (chosen) | `#[component]` |
|---|---|---|
| Lines of code, button and field | 219 and 354 (from 239 and 406) | 183 and 252, plus 162 in the macro crate |
| All visible after eject | yes | no: the setters are in another crate |
| Descriptions read from source | yes | loses every generated method |
| New crates | none | `chadcn-macros`, also in the app |

Compiler messages, completion and rustdoc were the same, and so were build times (2.1 s
clean, 0.15 s incremental). A trait with default methods was not used: an app would have
to import it, and after ejecting `field` it would have two traits of the same name. The
other components were moved to folders afterwards; only `choice` had setters to share.

## Tokens and themes

Components read `--cn-*` tokens and name no colour; the check enforces it. A theme is one
CSS file of data: colours as `light-dark(light, dark)`, corners, spacing, type, elevation,
motion. `neutral` is the default. `warm` takes its dark side from the podoes
`tokens.json` and its light side from podkit's `theme.css`. `<html class="light|dark">`
forces a side; without a class the system setting applies.

`crates/components/tests/contrast.rs` checks WCAG 2.2 AA for both themes and both sides:
4.5:1 for text on every surface and tint, 3:1 for control outlines, status marks and the
focus ring. It fails when an edge colour is weakened.

## Native first

| Need | Platform | Script |
|---|---|---|
| Dialog | `<dialog>`, invoker commands, `closedby` | unsaved-input guard; fallbacks |
| Menu | `popover="auto"`, anchor positioning | arrow keys, `aria-expanded` |
| Tooltip | `popover="manual"` | show on hover and focus, placement |
| Tabs | links need nothing | panel tabs: selection and arrows |
| Select | native `<select>`; open list styled with `appearance: base-select` | none |
| Long list with a search box | a native `<select>` underneath, shown without script | the ARIA combobox |
| Confirming a deletion | `<dialog>` and a `<form method="post">` | typed name, busy and error |
| Saving a settings form | the form's submit and reset buttons, shown without script | shown only when changed |
| Checkbox, switch, radio, segmented control | native inputs | none |
| Date | `<input type="date">` | none |
| Days with something on them | radios in a month table: a date input cannot grey out single days | month turning, arrow keys across months |
| Slider, stepper, file drop | native range, number and file inputs | shown value, the two buttons, the chosen name |

All scripts together are 45 kB, 12 kB gzipped; all component styles 64 kB, 11 kB
gzipped (unminified, without a theme). The open list of a select is styled where the
browser has `appearance: base-select` and stays the platform's elsewhere, without script
either way. Measured in Chromium 159: role, name, value and type-ahead are the same; an
arrow key on the closed control opens the list, where the Linux native control changes the
value in place.

Icons are inline SVG constants, so there is no sprite to serve and a typo does not
compile. Datastar is not a dependency: components forward its attributes, and their
scripts listen on `document`, so elements patched in by a server keep working.

## For AI agents and other tools

**One description per component, read from the source.** `chadcn_registry::describe` parses
the `.rs` file with `syn`: purpose, when to use and what instead, accessibility rules,
types with required parameters and optional properties (type, default, repeats, slot),
enums and their defaults, tokens, dependencies, examples. Defaults are read from what the
constructor writes, dependencies from imports and classes, tokens from the stylesheet. The
prose lives in the module docs, so rustdoc shows the same text, and the examples are doc
tests. A missing part is an error, so a test fails.

**The seam.** Tools use `chadcn-registry` as a library, or the binary:

| Need | Function | Command | Format |
|---|---|---|---|
| manifest | `catalog::manifest()` | `chadcn list --json` | `[{name, files, dependencies, hash}]` |
| description | `describe(name)`, `describe_all()` | `chadcn describe <name> --json` | `Description` |
| check | `check::run(dir)`, `check::fix`, `check::to_json` | `chadcn check --json [--fix] [dir]` | `[{file, line, rule, message, fix}]` |
| look | `look::look(root, request)` | `chadcn look <target> --json` | `{url, views: [{width, findings, screenshot, focus_order, tree}]}` |
| docs for an agent | `docs::for_llm` | `chadcn docs --llm` | text, or `Description`s |
| component for a need | `search::search(need, &descriptions)` | the MCP `search` tool | best first |
| agent server | `mcp::serve` | `chadcn mcp` | MCP over stdio |
| eject, compare, update | `App::{init, open, eject, diff, update}` | `init`, `eject`, `diff`, `update` | text |
| which component, where | `find(root, need)` | `chadcn find <word>...` | text |

**Search** is plain ranking over the descriptions: a rare word counts more than a common
one, a name or a "use when" line more than other prose, a "use instead" line counts for
the component it points to, and a short list of synonyms covers what people call things.
`crates/registry/tests/search.rs` is the table of needs and expected first answers; add a
row when an agent asks for something and gets the wrong component.

**Stable addresses.** The gallery serves `/c/{component}?state={state}&theme={theme}`: one
state alone, without animation. Themes are `neutral-light`, `neutral-dark`, `warm-light`,
`warm-dark`. `/index.json` lists every address. Hover has no address; a tool hovers.

**Recognisable markup.** Every component root has `data-ui="<kind>"` (`button`,
`icon-button`, `input`, `password`, `textarea`, `select`, `checkbox`, `switch`,
`radio-cards`, `dialog`, `menu`, `link-tabs`, `tab-panels`, `card`, `badge`, `table`,
`toast`, `toast-region`, `empty-state`, `tooltip`, `icon`).

**Messages to act on.** Types stop most mistakes at compile time. Run time panics name the
component, the instance and the change to make. Check findings carry a `fix`.

## Dependencies

| Crate | Where | Why |
|---|---|---|
| `maud` 0.27 | runtime | the templates |
| `syn`, `quote`, `proc-macro2` | registry | read descriptions from source |
| `serde`, `serde_json` | registry | `chadcn.json` and the JSON outputs |
| `thiserror` | registry | the error type |
| `axum` 0.8.9, `tokio` | gallery only | serve the gallery; the versions podkit pins |
| `proc-macro2` | registry | line numbers of the maud tokens `check` reads |

The command line is parsed by hand. The DevTools client is 300 lines over the browser's
debugging pipe, with no port and no websocket; a browser crate would bring an async
runtime and generated protocol types for the dozen calls used. `look` needs `sh` to hand
the browser its pipe, so it runs on Unix only. The MCP server is a line-based JSON-RPC
loop with no SDK.

## Not done

- The other components of the design system, and picking several values in a combobox.
- Minified assets.
- Testing in Firefox and Safari, and with a screen reader.
