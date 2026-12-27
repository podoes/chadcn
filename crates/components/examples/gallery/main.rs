//! The components' site: `cargo run --example gallery`.
//!
//! - `/?theme=warm-dark` is the front page, `/components/{component}` presents one.
//! - `/c/{component}?state={state}&theme={theme}` renders one state alone, without
//!   animation, for screenshots and tools.
//! - `/index.json` lists every such address.
//!
//! A component shows its source file. A click copies the path, or opens the URL in
//! `CHADCN_EDITOR_URL`, where `{path}` stands for the absolute path, such as
//! `vscode://file{path}`.

mod all;
mod code;
mod showcase;
mod site;
mod states;

use std::sync::LazyLock;

use axum::Router;
use axum::extract::{Path, Query};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use chadcn::Bundle;
use chadcn_components::PARTS;
use maud::{DOCTYPE, Markup, PreEscaped, html};
use states::State;

/// Theme id, theme stylesheet, light or dark.
const THEMES: [(&str, &str, &str); 4] = [
    ("neutral-light", "neutral", "light"),
    ("neutral-dark", "neutral", "dark"),
    ("warm-light", "warm", "light"),
    ("warm-dark", "warm", "dark"),
];

/// The neutral theme uses the system's fonts, which differ from one machine to the next.
/// The gallery shows it in the bundled ones, so a screenshot is the same everywhere.
const NEUTRAL_FONTS: &str = ":root{--cn-font-sans:\"Inter\",sans-serif;--cn-font-display:\"Inter\",sans-serif;--cn-font-mono:\"JetBrains Mono\",monospace}";

/// Nothing moves on a page that is photographed.
const STILL: &str = "*,*::before,*::after,::backdrop{animation:none!important;transition:none!important;caret-color:transparent!important}";

/// The components' styles and scripts; a theme goes in front of the styles.
static COMPONENTS: LazyLock<Bundle> = LazyLock::new(|| Bundle::new("", PARTS, &[]));

/// The states of every component folder.
static STATES: LazyLock<Vec<State>> = LazyLock::new(|| {
    let folders = all::FOLDERS.iter().flat_map(|(component, states)| {
        states.iter().map(move |&(name, view)| State {
            component,
            name,
            view,
        })
    });
    folders.collect()
});

const GALLERY_JS: &str = include_str!("gallery.js");

/// The component's source: what is shown, and a link to it when `editor` is a URL.
fn source(name: &str, editor: Option<&str>) -> Markup {
    let dir = chadcn_registry::catalog::component(name).map_or("", |c| c.dir);
    let file = format!("src/{dir}{name}.rs");
    let shown = format!("crates/components/{file}");
    html! {
        @if let Some(editor) = editor {
            a class="g-path" href=(editor.replace("{path}", &format!("{}/{file}", env!("CARGO_MANIFEST_DIR")))) {
                (shown)
            }
        } @else {
            button class="g-path" type="button" data-copy=(shown) title="Copy the path" { (shown) }
        }
    }
}

/// Whether a component takes the width of the page.
fn is_wide(component: &str) -> bool {
    matches!(
        component,
        "data_table" | "log_view" | "page_head" | "stat" | "table" | "top_bar"
    )
}

/// A state alone on its page, as wide as an application would give it.
fn stage(state: &State) -> Markup {
    if state.component == "app_shell" {
        return (state.view)();
    }
    let class = if is_wide(state.component) {
        "g-bare g-bare-page"
    } else {
        "g-bare"
    };
    html! { main class=(class) { ((state.view)()) } }
}

const PAGE_CSS: &str = include_str!("gallery.css");

const FONTS: [(&str, &[u8]); 3] = [
    (
        "inter",
        include_bytes!("fonts/inter-latin-wght-normal.woff2"),
    ),
    ("sora", include_bytes!("fonts/sora-latin-wght-normal.woff2")),
    (
        "jetbrains-mono",
        include_bytes!("fonts/jetbrains-mono-latin-wght-normal.woff2"),
    ),
];

#[derive(Default)]
struct Params {
    state: Option<String>,
    theme: Option<String>,
    q: Option<String>,
}

fn params(query: &[(String, String)]) -> Params {
    let mut params = Params::default();
    for (key, value) in query {
        match key.as_str() {
            "state" => params.state = Some(value.clone()),
            "theme" => params.theme = Some(value.clone()),
            "q" => params.q = Some(value.clone()),
            _ => {}
        }
    }
    params
}

fn theme(id: Option<&str>) -> Option<(&'static str, &'static str, &'static str)> {
    let id = id.unwrap_or("warm-dark");
    THEMES.into_iter().find(|theme| theme.0 == id)
}

fn document(
    title: &str,
    sheet: &str,
    mode: &str,
    bare: bool,
    state: &str,
    body: &Markup,
) -> Html<String> {
    let page = html! {
        (DOCTYPE)
        html lang="en" class=(mode) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " · chadcn" }
                link rel="stylesheet" href={ "/assets/" (sheet) ".css" };
                script src="/assets/gallery.js" defer {}
                @if sheet == "neutral" { style { (PreEscaped(NEUTRAL_FONTS)) } }
                @if bare { style { (PreEscaped(STILL)) } }
            }
            body data-state=(state) { (body) }
        }
    };
    Html(page.into_string())
}

async fn home(Query(query): Query<Vec<(String, String)>>) -> Response {
    match theme(params(&query).theme.as_deref()) {
        Some((id, sheet, mode)) => {
            document("Components", sheet, mode, false, "", &site::home(id)).into_response()
        }
        None => unknown(),
    }
}

async fn page(Path(name): Path<String>, Query(query): Query<Vec<(String, String)>>) -> Response {
    let editor = std::env::var("CHADCN_EDITOR_URL")
        .ok()
        .filter(|url| !url.is_empty());
    let Some((id, sheet, mode)) = theme(params(&query).theme.as_deref()) else {
        return unknown();
    };
    match site::component(&name, id, editor.as_deref()) {
        Some(body) => {
            document(&name.replace('_', " "), sheet, mode, false, "", &body).into_response()
        }
        None => unknown(),
    }
}

async fn search(Query(query): Query<Vec<(String, String)>>) -> Response {
    let params = params(&query);
    match theme(params.theme.as_deref()) {
        Some((id, ..)) => {
            Html(site::search(&params.q.unwrap_or_default(), id).into_string()).into_response()
        }
        None => unknown(),
    }
}

async fn component(
    Path(name): Path<String>,
    Query(query): Query<Vec<(String, String)>>,
) -> Response {
    let params = params(&query);
    let state = STATES.iter().find(|s| {
        s.component == name
            && params
                .state
                .as_deref()
                .is_none_or(|wanted| wanted == s.name)
    });
    match (state, theme(params.theme.as_deref())) {
        (Some(state), Some((_, sheet, mode))) => document(
            &format!("{name} {}", state.name),
            sheet,
            mode,
            true,
            state.name,
            &stage(state),
        )
        .into_response(),
        _ => unknown(),
    }
}

fn unknown() -> Response {
    (
        StatusCode::NOT_FOUND,
        "no such component, state or theme; see /index.json",
    )
        .into_response()
}

fn index() -> serde_json::Value {
    let states: Vec<_> = STATES
        .iter()
        .flat_map(|state| {
            THEMES.iter().map(move |theme| {
                serde_json::json!({
                    "component": state.component,
                    "state": state.name,
                    "theme": theme.0,
                    "url": format!("/c/{}?state={}&theme={}", state.component, state.name, theme.0),
                })
            })
        })
        .collect();
    serde_json::json!({ "states": states })
}

async fn asset(Path(name): Path<String>) -> Response {
    if name == "gallery.js" {
        let js = [COMPONENTS.js.as_str(), GALLERY_JS].concat();
        return ([(header::CONTENT_TYPE, "text/javascript")], js).into_response();
    }
    if let Some((_, bytes)) = FONTS
        .iter()
        .find(|f| name.strip_suffix(".woff2") == Some(f.0))
    {
        return ([(header::CONTENT_TYPE, "font/woff2")], *bytes).into_response();
    }
    let Some(sheet) = name
        .strip_suffix(".css")
        .and_then(|name| chadcn_registry::catalog::theme(name).ok())
    else {
        return unknown();
    };
    let components = COMPONENTS
        .css
        .replace(":focus-visible", ":is(:focus-visible, .g-focused)");
    let css = [sheet, &components, PAGE_CSS].concat();
    ([(header::CONTENT_TYPE, "text/css")], css).into_response()
}

fn router() -> Router {
    Router::new()
        .route("/", get(home))
        .route("/components/{name}", get(page))
        .route("/search", get(search))
        .route("/c/{component}", get(component))
        .route("/index.json", get(|| async { axum::Json(index()) }))
        .route("/assets/{name}", get(asset))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").unwrap_or_else(|_| "4600".to_owned());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    #[allow(clippy::print_stdout, reason = "the address is the example's output")]
    {
        println!("gallery on http://{}", listener.local_addr()?);
    }
    axum::serve(listener, router()).await
}

#[cfg(test)]
mod test {
    use std::collections::BTreeSet;
    use std::path::Path;

    use chadcn_look::{Options, Page, find, inspect};

    use super::{STATES, index, router, site, source};

    /// What each approved picture shows: both sides of the design, and a phone.
    const APPROVED: [(&str, u32); 3] = [
        ("neutral-light", 390),
        ("neutral-light", 1440),
        ("warm-dark", 1440),
    ];

    /// Every state against the picture the owner approved. What differs or is new stays in
    /// `target/approval`; `scripts/approve.sh` takes it from there.
    #[tokio::test(flavor = "multi_thread")]
    async fn every_state_looks_as_approved() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let gallery = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router()).await });
        let problems = tokio::task::spawn_blocking(move || {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            let approved = root.join("tests/approved");
            let out = root.join("../../target/approval");
            let _ = std::fs::remove_dir_all(&out);
            let mut left: BTreeSet<_> = std::fs::read_dir(&approved)
                .into_iter()
                .flatten()
                .map(|file| file.unwrap().path())
                .collect();
            let mut page = Page::open(&find(None).unwrap()).unwrap();
            let mut problems = Vec::new();
            for state in STATES.iter() {
                for (theme, width) in APPROVED {
                    let address =
                        format!("c/{}?state={}&theme={theme}", state.component, state.name);
                    let name = address.replace(|c: char| !c.is_ascii_alphanumeric(), "-");
                    let picture = approved.join(format!("{name}-{width}.png"));
                    let known = left.remove(&picture);
                    let mut options = Options::default();
                    options.widths = vec![width];
                    options.out.clone_from(&out);
                    options.reference = known.then_some(picture);
                    let url = format!("{gallery}/{address}");
                    let report = inspect(&mut page, &url, &options).unwrap();
                    match &report.views[0].difference {
                        None => problems.push(format!("new: {address} {width}px")),
                        Some(d) => {
                            if let Some(region) = d.regions.first() {
                                problems.push(format!(
                                    "changed: {address} {width}px at {}; {}",
                                    region.selector.as_deref().unwrap_or("the page"),
                                    d.picture.display()
                                ));
                            }
                        }
                    }
                }
            }
            problems.extend(
                left.iter()
                    .map(|p| format!("no such state: {}", p.display())),
            );
            problems
        })
        .await
        .unwrap();
        assert!(
            problems.is_empty(),
            "{} pictures are not as approved. Look at each in target/approval and show them \
             to the owner; only they approve (scripts/approve.sh).\n{}",
            problems.len(),
            problems.join("\n")
        );
    }

    /// Every address of `/index.json` in a real browser, on a phone and on a desktop.
    #[tokio::test(flavor = "multi_thread")]
    async fn look_has_no_findings_on_any_state() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let gallery = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router()).await });
        let found = tokio::task::spawn_blocking(move || {
            let mut page = Page::open(&find(None).unwrap()).unwrap();
            let mut options = Options::default();
            options.out = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/gallery-shots").into();
            let mut found = String::new();
            let index = index();
            let states = index["states"].as_array().unwrap().iter();
            let addresses = states.map(|state| state["url"].as_str().unwrap());
            let pages = site::addresses("neutral-light");
            for address in addresses.chain(pages.iter().map(String::as_str)) {
                let url = format!("{gallery}{address}");
                let report = inspect(&mut page, &url, &options).unwrap();
                if report.has_findings() {
                    found.push_str(&report.to_text(false));
                }
            }
            found
        })
        .await
        .unwrap();
        assert!(found.is_empty(), "{found}");
    }

    #[test]
    fn every_component_has_states_and_every_state_is_marked() {
        for component in &chadcn_registry::catalog::COMPONENTS {
            assert!(
                STATES.iter().any(|s| s.component == component.name),
                "add examples.rs with a state to the folder of `{}`",
                component.name
            );
        }
        for state in STATES.iter() {
            let html = (state.view)().into_string();
            assert!(
                html.contains("data-ui="),
                "{} {}",
                state.component,
                state.name
            );
        }
    }

    #[test]
    fn a_component_shows_its_file_and_opens_it_in_the_configured_editor() {
        let copy = source("button", None).into_string();
        assert!(
            copy.contains("data-copy=\"crates/components/src/forms/button/button.rs\""),
            "{copy}"
        );
        let open = source("badge", Some("ed://open{path}")).into_string();
        let href = concat!(
            "href=\"ed://open",
            env!("CARGO_MANIFEST_DIR"),
            "/src/display/badge/badge.rs\""
        );
        assert!(open.contains(href), "{open}");
    }

    #[test]
    fn ids_are_unique_on_every_page() {
        for address in site::addresses("warm-dark") {
            let name = address
                .strip_prefix("/components/")
                .and_then(|a| a.split('?').next());
            let html = match name {
                Some(name) => site::component(name, "warm-dark", None).unwrap(),
                None => site::home("warm-dark"),
            }
            .into_string();
            let mut ids: Vec<&str> = html
                .split(" id=\"")
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .collect();
            ids.sort_unstable();
            let repeated: Vec<_> = ids.windows(2).filter(|w| w[0] == w[1]).collect();
            assert!(repeated.is_empty(), "{address}: {repeated:?}");
        }
    }

    #[test]
    fn every_state_has_code_to_copy() {
        for state in STATES.iter() {
            let examples = chadcn_registry::catalog::component(state.component)
                .unwrap()
                .examples;
            let code = super::code::of_state(examples, state.name).unwrap_or_default();
            assert!(!code.is_empty(), "{} {}", state.component, state.name);
            for left in ["data-gallery-focus", "column(&", "row(&", "\"g-"] {
                assert!(
                    !code.contains(left),
                    "{} {}: {code}",
                    state.component,
                    state.name
                );
            }
        }
    }

    /// Every piece of Rust a component's page offers to copy, in a new app outside the
    /// workspace. An example's imports are all it needs and no more.
    #[test]
    fn all_code_to_copy_compiles_in_an_app() {
        use std::fmt::Write as _;

        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = workspace.join("target/gallery-snippets");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        chadcn_registry::App::init(&root, chadcn_registry::Init::default()).unwrap();
        let manifest = format!(
            "[package]\nname = \"gallery-snippets\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
             [dependencies]\nchadcn = {{ path = {:?} }}\nchadcn-components = {{ path = {:?} }}\n\
             maud = \"0.27.0\"\n\n[workspace]\n",
            workspace.join("crates/chadcn"),
            workspace.join("crates/components")
        );
        std::fs::write(root.join("Cargo.toml"), manifest).unwrap();
        // The same versions as the workspace, so nothing is downloaded.
        std::fs::copy(workspace.join("Cargo.lock"), root.join("Cargo.lock")).unwrap();

        let mut app =
            "#![allow(unused, reason = \"snippets\")]\nmod ui;\nfn main() {}\n".to_owned();
        for state in STATES.iter() {
            let examples = chadcn_registry::catalog::component(state.component)
                .unwrap()
                .examples;
            let code = super::code::of_state(examples, state.name).unwrap();
            let (imports, code) = code.split_once("\n\n").unwrap();
            // The helpers follow the expression that a view returns.
            let helpers = ["\n\nfn ", "\n\nconst "]
                .iter()
                .filter_map(|start| code.find(start))
                .min();
            let (view, helpers) = code.split_at(helpers.unwrap_or(code.len()));
            let name = state.name.replace('-', "_");
            let component = state.component;
            write!(
                app,
                "#[deny(unused_imports)]\nmod {component}_{name}_example {{\n{imports}\nfn view() -> maud::Markup {{\n{view}\n}}{helpers}\n}}\n"
            )
            .unwrap();
        }
        for d in chadcn_registry::describe_all().unwrap() {
            let usage = super::code::of_docs(&d.examples[0]);
            write!(
                app,
                "mod {0}_usage {{ fn usage() {{\n{usage}\n}} }}\nmod {0}_import {{ {1} }}\n",
                d.name,
                site::import(&d)
            )
            .unwrap();
        }
        std::fs::write(root.join("src/main.rs"), app).unwrap();
        let output = std::process::Command::new(env!("CARGO"))
            .args(["check", "--offline", "--quiet"])
            .env("CARGO_TARGET_DIR", workspace.join("target/example-app"))
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn search_finds_half_a_name_and_a_need() {
        let first = |typed| {
            let html = site::search(typed, "warm-dark").into_string();
            html.split("href=\"")
                .nth(1)
                .and_then(|h| h.split('"').next())
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(first("butt"), "/components/button?theme=warm-dark");
        assert_eq!(
            first("pick a date"),
            "/components/date_picker?theme=warm-dark"
        );
        assert_eq!(first("qqqq"), "");
    }
}
