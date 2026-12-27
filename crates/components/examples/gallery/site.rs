//! The pages people read: the front page and one page for each component. All of it comes
//! from the components' sources, and the frame around it is made of the components.

use std::sync::LazyLock;

use chadcn::{Attributes, Id, Label};
use chadcn_components::app_shell::AppShell;
use chadcn_components::button::{Button, Variant};
use chadcn_components::code_block::CodeBlock;
use chadcn_components::command_menu::{CommandItem, CommandMenu, CommandResults};
use chadcn_components::menu::{Item, Menu};
use chadcn_components::sidebar::{NavGroup, NavItem, Sidebar};
use chadcn_components::table::Table;
use chadcn_components::tabs::TabPanels;
use chadcn_components::top_bar::TopBar;
use chadcn_registry::catalog;
use chadcn_registry::{Description, Type, Variants, describe_all};
use maud::{Markup, Render, html};

use crate::states::State;
use crate::{STATES, code, is_wide, showcase, source};

/// The folders of the components, in the order they are shown.
const GROUPS: [(&str, &str); 4] = [
    ("forms", "Forms"),
    ("display", "Display"),
    ("navigation", "Navigation"),
    ("overlays", "Overlays"),
];

const THEMES: [(&str, &str); 4] = [
    ("neutral-light", "Neutral light"),
    ("neutral-dark", "Neutral dark"),
    ("warm-light", "Warm light"),
    ("warm-dark", "Warm dark"),
];

const SEARCH: Id<'static> = Id::new("site-search");

/// A component, with what the pages say about it.
struct Entry {
    about: Description,
    group: &'static str,
    title: String,
}

/// Every component, group by group.
static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let mut entries: Vec<Entry> = describe_all()
        .expect("every component is described")
        .into_iter()
        .map(|about| Entry {
            group: catalog::component(about.name)
                .map_or("", |c| c.dir.split_once('/').map_or("", |d| d.0)),
            title: words(about.name),
            about,
        })
        .collect();
    // Stable, so that each group stays in the order of the names.
    entries.sort_by_key(|e| GROUPS.iter().position(|g| g.0 == e.group));
    entries
});

/// `radio-cards` or `radio_cards` as words.
fn words(name: &str) -> String {
    let mut words = name.replace(['-', '_'], " ");
    words[..1].make_ascii_uppercase();
    words
}

fn address(name: &str, theme: &str) -> String {
    format!("/components/{name}?theme={theme}")
}

/// Text with `code` in it. A type of another component links to its page.
fn prose(text: &str, own: &str, theme: &str) -> Markup {
    let text = text
        .replace("# Panics", "")
        .replace("\n", " ")
        .replace("  If ", " Panics if ");
    html! {
        @for (at, part) in text.split('`').enumerate() {
            @if at % 2 == 0 { (part) } @else {
                @match ENTRIES.iter().find(|e| e.about.types.iter().any(|t| t.name == part)) {
                    Some(e) if e.about.name != own => a href=(address(e.about.name, theme)) { (part) },
                    _ => code { (part) },
                }
            }
        }
    }
}

/// States that show a component holds under strain. They are checked, not presented.
fn is_strain(state: &str) -> bool {
    matches!(
        state,
        "focus" | "long" | "edges" | "ends" | "large" | "busy-row"
    ) || ["-500", "-few", "-gaps", "-long"]
        .iter()
        .any(|end| state.ends_with(end))
}

/// The class of the window around a state that needs a page of its own: what opens over
/// the page, and what fills one.
fn window(state: &State) -> Option<&'static str> {
    match (state.component, state.name) {
        ("app_shell", "open") => Some("g-window g-window-phone"),
        ("app_shell", _) | ("date_range", "open") | (_, "wide") => Some("g-window g-window-page"),
        ("menu" | "tooltip", "open") => Some("g-window g-window-low"),
        (_, state) if state.starts_with("open") => Some("g-window"),
        _ => None,
    }
}

/// A state as it is drawn: in the page, or in a window of its own.
fn view(state: &State, theme: &str) -> Markup {
    if let Some(class) = window(state) {
        return html! {
            div class=(class) {
                iframe src={ "/c/" (state.component) "?state=" (state.name) "&theme=" (theme) }
                    loading="lazy" inert title={ (words(state.component)) ", " (state.name) } {}
            }
        };
    }
    let wide = is_wide(state.component);
    html! { div class=(if wide { "g-stage g-stage-wide" } else { "g-stage" }) { ((state.view)()) } }
}

/// A state and the code that draws it.
fn example(state: &State, theme: &str) -> Markup {
    let title = format!("{} example", words(state.name));
    let id = format!("example-{}-tabs", state.name);
    let code = catalog::component(state.component)
        .ok()
        .and_then(|c| code::of_state(c.examples, state.name))
        .unwrap_or_default();
    TabPanels::new(Id::new(&id), Label(&title))
        .panel("Preview", view(state, theme))
        .panel(
            "Code",
            CodeBlock::new(Label("Code of the example"), &code)
                .copy()
                .render(),
        )
        .class("g-example")
        .render()
}

/// The address of every entry's page.
fn links(theme: &str) -> Vec<(&'static Entry, String)> {
    let link = |e: &'static Entry| (e, address(e.about.name, theme));
    ENTRIES.iter().map(link).collect()
}

/// What Ctrl K lists for `typed`: the components that fit it, or all of them.
fn results<'a>(typed: &'a str, links: &'a [(&Entry, String)]) -> CommandResults<'a> {
    let mut results = CommandResults::new(SEARCH).empty("No component fits that");
    let row = |(e, link): &'a (&Entry, String)| {
        CommandItem::link(&e.title, link).detail(&e.about.purpose)
    };
    let typed = typed.trim();
    if typed.is_empty() {
        for (group, title) in GROUPS {
            results = results.group(title);
            for entry in links.iter().filter(|(e, _)| e.group == group) {
                results = results.item(row(entry));
            }
        }
        return results;
    }
    // Half a name finds its component; the registry's search needs whole words.
    let named = typed.to_ascii_lowercase();
    let mut fits: Vec<&str> = ENTRIES
        .iter()
        .filter(|e| e.title.to_ascii_lowercase().contains(&named))
        .map(|e| e.about.name)
        .collect();
    let all: Vec<Description> = ENTRIES.iter().map(|e| e.about.clone()).collect();
    for found in chadcn_registry::search::search(typed, &all) {
        if !fits.contains(&found.name) {
            fits.push(found.name);
        }
    }
    for name in fits.into_iter().take(8) {
        if let Some(entry) = links.iter().find(|(e, _)| e.about.name == name) {
            results = results.item(row(entry));
        }
    }
    results.highlight(typed)
}

pub(crate) fn search(typed: &str, theme: &str) -> Markup {
    results(typed, &links(theme)).render()
}

/// The frame every page shares. `path` is the page itself, for the themes to link to.
fn frame(current: Option<&str>, path: &str, theme: &str, content: Markup) -> Markup {
    let home = format!("/?theme={theme}");
    let links = links(theme);
    let mut nav = Sidebar::new(Label("Components"))
        .header(html! { a class="g-brand" href=(home) { "chadcn" } });
    let start = NavItem::new("Overview", &home);
    nav = nav.group(NavGroup::new().item(if current.is_none() {
        start.current()
    } else {
        start
    }));
    for (group, title) in GROUPS {
        let mut list = NavGroup::new().title(title);
        for (e, link) in links.iter().filter(|(e, _)| e.group == group) {
            let item = NavItem::new(&e.title, link);
            list = list.item(if current == Some(e.about.name) {
                item.current()
            } else {
                item
            });
        }
        nav = nav.group(list);
    }
    let themes: Vec<String> = THEMES
        .iter()
        .map(|t| format!("{path}?theme={}", t.0))
        .collect();
    let mut choose = Menu::new(Id::new("site-theme"), Label("Theme")).align_end();
    for ((id, name), link) in THEMES.iter().zip(&themes) {
        let mut item = Item::link(name, link);
        if *id == theme {
            item = item
                .icon(chadcn_components::icon::CHECK)
                .attr("aria-current", "true");
        }
        choose = choose.item(item);
    }
    let search = CommandMenu::new(SEARCH, Label("Search components"))
        .placeholder("Search by name or by need, such as “pick a date”")
        .results(results("", &links))
        .attr("data-gallery-search", theme);
    let bar = TopBar::new().start(search.render()).end(choose.render());
    AppShell::new(Id::new("site"), nav.render())
        .top(bar.render())
        .content(content)
        .render()
}

/// The front page.
pub(crate) fn home(theme: &str) -> Markup {
    let content = html! {
        div class="g-home" {
            header class="g-hero" {
                h1 { "Components for maud that you own" }
                p {
                    "Use them from the library. When one needs to be different, copy its source "
                    "into your app and change it."
                }
                div class="g-row" {
                    (Button::link("Browse components", "#components").variant(Variant::Primary))
                    (Button::link("Set up", "#set-up"))
                }
            }
            (showcase::showcase())
            section id="set-up" class="g-setup" {
                h2 { "Set up" }
                ol {
                    li {
                        div { h3 { "Install the command" } p { "From a checkout of this repository." } }
                        (CodeBlock::new(Label("Install the command"), "cargo install --path crates/registry").copy())
                    }
                    li {
                        div { h3 { "Prepare your app" } p { "Writes the theme and a " code { "ui" } " module." } }
                        (CodeBlock::new(Label("Prepare your app"), "chadcn init --theme warm").copy())
                    }
                    li {
                        div { h3 { "Use a component" } p { "It renders inside " code { "html!" } "." } }
                        (CodeBlock::new(Label("Use a component"), "use crate::ui::button::Button;\n\nhtml! { (Button::new(\"Deploy\")) }").copy())
                    }
                }
            }
            section id="components" {
                h2 { "Components" }
                @for (group, title) in GROUPS {
                    h3 class="g-group" { (title) }
                    ul class="g-tiles" {
                        @for e in ENTRIES.iter().filter(|e| e.group == group) { li { (tile(e, theme)) } }
                    }
                }
            }
        }
    };
    frame(None, "/", theme, content)
}

/// A component in the index: a small picture of it, live, over its name.
fn tile(e: &Entry, theme: &str) -> Markup {
    let mut states = STATES.iter().filter(|s| s.component == e.about.name);
    let first = states.clone().next();
    let shown = states
        .find(|s| s.name == "open" && s.component != "app_shell")
        .or(first);
    html! {
        // The view may hold links, so the tile is not one: its name's link covers it.
        div class="g-tile" {
            div class="g-tile-view" aria-hidden="true" inert {
                @if let Some(state) = shown { div { (view(state, theme)) } }
            }
            a href=(address(e.about.name, theme)) { (e.title) }
        }
    }
}

/// The line that brings a component into an app.
pub(crate) fn import(d: &Description) -> String {
    let name = d.name;
    let types: Vec<&str> = d.types.iter().map(|t| t.name.as_str()).collect();
    match types.as_slice() {
        [] => format!("use crate::ui::{name};"),
        [only] => format!("use crate::ui::{name}::{only};"),
        types => format!("use crate::ui::{name}::{{{}}};", types.join(", ")),
    }
}

/// The page of one component, if there is one called `name`.
pub(crate) fn component(name: &str, theme: &str, editor: Option<&str>) -> Option<Markup> {
    let at = ENTRIES.iter().position(|e| e.about.name == name)?;
    let e = &ENTRIES[at];
    let d = &e.about;
    let states: Vec<&State> = STATES.iter().filter(|s| s.component == name).collect();
    let (first, others) = states.split_first()?;
    let (strain, others): (Vec<&State>, Vec<&State>) =
        others.iter().partition(|s| is_strain(s.name));
    let import = import(d);
    let eject = format!("chadcn eject {name}");
    let content = html! {
        div class="g-doc" {
            article {
                header {
                    h1 { (e.title) }
                    p class="g-lede" { (prose(&d.purpose, name, theme)) }
                    (source(name, editor))
                }
                (example(first, theme))
                section id="install" {
                    h2 { "Install" }
                    p { "The library has it already. Import it:" }
                    (CodeBlock::new(Label("Import"), &import).copy())
                    p { "To change how it looks or works, copy its source into your app. The import stays the same." }
                    (CodeBlock::new(Label("Copy the source"), &eject).copy())
                }
                section id="usage" {
                    h2 { "Usage" }
                    @if let Some(usage) = d.examples.first() {
                        (CodeBlock::new(Label("Usage"), &code::of_docs(usage)).copy())
                    }
                    div class="g-when" {
                        div {
                            h3 { "Use it when" }
                            ul { @for line in &d.use_when { li { (prose(line, name, theme)) } } }
                        }
                        div {
                            h3 { "Use something else for" }
                            ul { @for line in &d.use_instead { li { (prose(line, name, theme)) } } }
                        }
                    }
                }
                @if !others.is_empty() {
                    section id="examples" {
                        h2 { "Examples" }
                        @for state in &others {
                            h3 id={ "example-" (state.name) } { (words(state.name)) }
                            (example(state, theme))
                        }
                    }
                }
                section id="accessibility" {
                    h2 { "Accessibility" }
                    ul { @for line in &d.accessibility { li { (prose(line, name, theme)) } } }
                }
                @if !d.types.is_empty() {
                    section id="reference" {
                        h2 { "Reference" }
                        @for t in &d.types { (reference(t, name, theme)) }
                        @for v in &d.variants { (values(v, name, theme)) }
                    }
                }
                @if !strain.is_empty() {
                    section id="tested" {
                        h2 { "Also tested" }
                        p { "States that are checked in a browser but are nothing to copy." }
                        ul class="g-links" {
                            @for state in &strain {
                                li { a href={ "/c/" (name) "?state=" (state.name) "&theme=" (theme) } { (words(state.name)) } }
                            }
                        }
                    }
                }
                (pager(at, theme))
            }
            nav class="g-toc" aria-label="On this page" {
                strong { "On this page" }
                a href="#install" { "Install" }
                a href="#usage" { "Usage" }
                @if !others.is_empty() {
                    a href="#examples" { "Examples" }
                    @for state in &others {
                        a class="g-toc-sub" href={ "#example-" (state.name) } { (words(state.name)) }
                    }
                }
                a href="#accessibility" { "Accessibility" }
                @if !d.types.is_empty() { a href="#reference" { "Reference" } }
                @if !strain.is_empty() { a href="#tested" { "Also tested" } }
            }
        }
    };
    Some(frame(
        Some(name),
        &format!("/components/{name}"),
        theme,
        content,
    ))
}

/// How a type is built, and everything it can be told.
fn reference(t: &Type, own: &str, theme: &str) -> Markup {
    let signature: Vec<String> = t
        .constructors
        .iter()
        .map(|c| {
            let required: Vec<String> = c
                .required
                .iter()
                .map(|p| format!("{}: {}", p.name, p.ty))
                .collect();
            format!("{}::{}({})", t.name, c.name, required.join(", "))
        })
        .collect();
    let label = format!("Methods of {}", t.name);
    let mut table = Table::new(Label(&label))
        .row_headers()
        .stacked()
        .column("Method")
        .column("Without it")
        .column("What it does");
    for p in &t.properties {
        table = table.row([
            html! { code { "." (p.name) "(" (p.types.join(", ")) ")" } },
            html! { @if p.repeats { "none; may repeat" } @else { code { (p.default) } } },
            prose(&p.doc, own, theme),
        ]);
    }
    html! {
        h3 { code { (t.name) } }
        p { (prose(&t.doc, own, theme)) }
        (CodeBlock::new(Label("Constructors"), &signature.join("\n")))
        @if !t.properties.is_empty() { (table.class("g-api")) }
    }
}

fn values(v: &Variants, own: &str, theme: &str) -> Markup {
    let label = format!("Values of {}", v.name);
    let mut table = Table::new(Label(&label))
        .row_headers()
        .stacked()
        .column("Value")
        .column("What it means");
    for value in &v.values {
        table = table.row([
            html! { code { (v.name) "::" (value.name) } @if value.default { " (default)" } },
            prose(&value.doc, own, theme),
        ]);
    }
    html! {
        h3 { code { (v.name) } }
        p { (prose(&v.doc, own, theme)) }
        (table.class("g-api"))
    }
}

fn pager(at: usize, theme: &str) -> Markup {
    let link = |e: &Entry, says: &str| {
        html! {
            a href=(address(e.about.name, theme)) { span { (says) } strong { (e.title) } }
        }
    };
    html! {
        nav class="g-pager" aria-label="Other components" {
            @if let Some(e) = at.checked_sub(1).and_then(|at| ENTRIES.get(at)) { (link(e, "Previous")) }
            @if let Some(e) = ENTRIES.get(at + 1) { (link(e, "Next")) }
        }
    }
}

/// The address of every page, for the tests.
#[cfg(test)]
pub(crate) fn addresses(theme: &str) -> Vec<String> {
    let pages = ENTRIES.iter().map(|e| address(e.about.name, theme));
    std::iter::once(format!("/?theme={theme}"))
        .chain(pages)
        .collect()
}
