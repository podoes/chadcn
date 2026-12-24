//! Every component in every state: `cargo run --example gallery`.
//!
//! - `/?theme=warm-dark` shows everything on one page.
//! - `/c/{component}?state={state}&theme={theme}` renders one state alone, without
//!   animation, for screenshots and tools.
//! - `/index.json` lists every such address.

mod states;

use axum::Router;
use axum::extract::{Path, Query};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use chadcn::Label;
use chadcn_components::tabs::LinkTabs;
use maud::{DOCTYPE, Markup, PreEscaped, html};
use states::STATES;

/// Theme id, theme stylesheet, light or dark.
const THEMES: [(&str, &str, &str); 4] = [
    ("neutral-light", "neutral", "light"),
    ("neutral-dark", "neutral", "dark"),
    ("warm-light", "warm", "light"),
    ("warm-dark", "warm", "dark"),
];

const COMPONENT_CSS: &str = concat!(
    include_str!("../../src/base.css"),
    include_str!("../../src/badge.css"),
    include_str!("../../src/button.css"),
    include_str!("../../src/card.css"),
    include_str!("../../src/choice.css"),
    include_str!("../../src/dialog.css"),
    include_str!("../../src/empty_state.css"),
    include_str!("../../src/field.css"),
    include_str!("../../src/icon.css"),
    include_str!("../../src/menu.css"),
    include_str!("../../src/table.css"),
    include_str!("../../src/tabs.css"),
    include_str!("../../src/toast.css"),
    include_str!("../../src/tooltip.css"),
);

const SCRIPT: &str = concat!(
    include_str!("../../src/base.js"),
    include_str!("../../src/dialog.js"),
    include_str!("../../src/field.js"),
    include_str!("../../src/menu.js"),
    include_str!("../../src/tabs.js"),
    include_str!("../../src/toast.js"),
    include_str!("../../src/tooltip.js"),
    include_str!("gallery.js"),
);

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
}

fn params(query: &[(String, String)]) -> Params {
    let mut params = Params::default();
    for (key, value) in query {
        match key.as_str() {
            "state" => params.state = Some(value.clone()),
            "theme" => params.theme = Some(value.clone()),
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
                @if bare {
                    style { (PreEscaped("*,*::before,*::after,::backdrop{animation:none!important;transition:none!important}")) }
                }
            }
            body data-state=(state) { (body) }
        }
    };
    Html(page.into_string())
}

fn overview(id: &str, sheet: &str, mode: &str) -> Html<String> {
    let descriptions = chadcn_registry::describe_all().expect("every component is described");
    let mut switch = LinkTabs::new(Label("Theme"));
    let links: Vec<String> = THEMES.iter().map(|t| format!("/?theme={}", t.0)).collect();
    for (theme, link) in THEMES.iter().zip(&links) {
        switch = if theme.0 == id {
            switch.current(theme.0, link)
        } else {
            switch.tab(theme.0, link)
        };
    }
    let body = html! {
        div class="g-shell" {
            nav class="g-side" aria-label="Components" {
                strong { "chadcn" }
                @for d in &descriptions { a href={ "#" (d.name) } { (d.name.replace('_', " ")) } }
            }
            main class="g-main" {
                header class="g-head" {
                    h1 { "Components" }
                    p { "Components you own, for maud applications." }
                    (switch)
                }
                @for d in &descriptions {
                    section id=(d.name) class="g-section" {
                        h2 { (d.name.replace('_', " ")) }
                        p { (d.purpose.replace('`', "")) }
                        div class="g-states" {
                            @for state in STATES.iter().filter(|s| s.component == d.name) {
                                figure class="g-state" {
                                    figcaption {
                                        a href={ "/c/" (d.name) "?state=" (state.name) "&theme=" (id) } { (state.name) }
                                    }
                                    div class="g-stage" { ((state.view)()) }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    document("Components", sheet, mode, false, "", &body)
}

async fn home(Query(query): Query<Vec<(String, String)>>) -> Response {
    match theme(params(&query).theme.as_deref()) {
        Some((id, sheet, mode)) => overview(id, sheet, mode).into_response(),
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
            &html! { main class="g-bare" { ((state.view)()) } },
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
        return ([(header::CONTENT_TYPE, "text/javascript")], SCRIPT).into_response();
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
    let css = [sheet, COMPONENT_CSS, PAGE_CSS].concat();
    ([(header::CONTENT_TYPE, "text/css")], css).into_response()
}

fn router() -> Router {
    Router::new()
        .route("/", get(home))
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
    use chadcn_look::{Options, Page, find, inspect};

    use super::{STATES, index, router};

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
            for state in index()["states"].as_array().unwrap() {
                let url = format!("{gallery}{}", state["url"].as_str().unwrap());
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
        for component in chadcn_registry::catalog::COMPONENTS {
            assert!(
                STATES.iter().any(|s| s.component == component.name),
                "add a state for `{}` to states.rs",
                component.name
            );
        }
        for state in STATES {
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
    fn ids_are_unique_across_the_overview() {
        let html: String = STATES.iter().map(|s| (s.view)().into_string()).collect();
        let mut ids: Vec<&str> = html
            .split(" id=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        ids.sort_unstable();
        let repeated: Vec<_> = ids.windows(2).filter(|w| w[0] == w[1]).collect();
        assert!(repeated.is_empty(), "{repeated:?}");
    }
}
