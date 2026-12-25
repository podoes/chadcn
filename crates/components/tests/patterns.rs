//! The save bar, the confirm dialog, the combobox, the copy and secret fields,
//! unavailable options and the wide dialog, in a real browser with Datastar and a server that answers as an app's would.

#![allow(clippy::unwrap_used, reason = "helpers of tests fail the test too")]

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::{Path, Query};
use axum::http::header;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use chadcn::{Attributes, Bundle, Id, Label};
use chadcn_components::PARTS;
use chadcn_components::button::Button;
use chadcn_components::choice::{RadioCard, RadioCards};
use chadcn_components::combobox::{Combobox, ComboboxOptions};
use chadcn_components::confirm_dialog::ConfirmDialog;
use chadcn_components::dialog::Dialog;
use chadcn_components::field::{CopyField, Input, SecretField};
use chadcn_components::menu::{Item, Menu};
use chadcn_components::save_bar::SaveBar;
use chadcn_look::{Key, Page, find};
use maud::{Markup, Render, html};
use serde_json::json;

const SECRET: &str = "sk_live_9f8e7d\nsecond-line";
const DELETE: Id<'static> = Id::new("delete-volume");

static BUNDLE: LazyLock<Bundle> = LazyLock::new(|| {
    Bundle::new(
        chadcn_registry::catalog::theme("neutral").unwrap(),
        PARTS,
        &[],
    )
});

fn save_page() -> Markup {
    html! {
        form #first data-on:submit="@post('/save/ok')" {
            (Input::new(Label("Name"), "name").value("api").flag("data-bind:name"))
            (SaveBar::new(&["name"]))
        }
        form #second data-on:submit="@post('/save/fail')" {
            (Input::new(Label("Host"), "host").value("mail").flag("data-bind:host"))
            (SaveBar::new(&["host"]))
        }
    }
}

fn confirm_page() -> Markup {
    html! {
        @for (row, name) in [(1, "orders"), (2, "users")] {
            (Button::new("Delete").opens(DELETE).attr("id", format_args!("row-{row}"))
                .attr("data-on:click", format_args!("$row = {row}; $rowname = '{name}'")))
        }
        (ConfirmDialog::new(DELETE, "Delete this volume?", "Its files are lost.",
            Label("Delete volume"))
            .name_signal("rowname").type_to_confirm()
            .attr("data-on:submit", "@post('/delete/' + $row)"))
    }
}

fn options_page() -> Markup {
    html! {
        (Menu::new(Id::new("off"), Label("Actions")).disabled(true).item(Item::button("Go")))
        (RadioCards::new(Label("Recipe"), "recipe")
            .item(RadioCard::new("a", "A", "First."))
            .item(RadioCard::new("b", "B", "Unavailable.").disabled(true))
            .item(RadioCard::new("c", "C", "Third."))
            .selected("a")
            .stacked())
        (Dialog::new(Id::new("wide"), "Compare").wide().body(html! { "Two recipes." }))
    }
}

fn combo_page() -> Markup {
    html! {
        (Combobox::new(Label("Region"), "region").placeholder("Choose a region")
            .group("Europe").detailed("fsn", "Falkenstein", "Germany")
            .detailed("hki", "Helsinki", "Finland")
            .group("America").option("ash", "Ashburn")
            .flag("data-bind:region"))
        p #signal data-text="$region" {}
        (Combobox::new(Label("Repository"), "repo")
            .search("@get('/repos?q=' + encodeURIComponent(el.value))"))
    }
}

fn secret_page() -> Markup {
    html! {
        (SecretField::new(Label("API key"), "key", "/secret/ok"))
        (SecretField::new(Label("Other key"), "denied", "/secret/denied"))
        (CopyField::new(Label("Address"), "address", "postgres://db:5432/api"))
    }
}

async fn page(Path(name): Path<String>) -> Html<String> {
    let body = match name.as_str() {
        "save" => save_page(),
        "confirm" => confirm_page(),
        "combo" => combo_page(),
        "options" => options_page(),
        _ => secret_page(),
    };
    Html(
        html! {
            (maud::DOCTYPE)
            meta charset="utf-8";
            // Without it a narrow window lays the page out at 980px.
            meta name="viewport" content="width=device-width, initial-scale=1";
            link rel="stylesheet" href="/app.css";
            script type="module" src="/datastar.js" {}
            script src="/app.js" defer {}
            body { (body) }
        }
        .into_string(),
    )
}

fn event(name: &str, lines: &str) -> Response {
    (
        [(header::CONTENT_TYPE, "text/event-stream")],
        format!("event: {name}\n{lines}\n\n"),
    )
        .into_response()
}

fn signals(json: &str) -> Response {
    event("datastar-patch-signals", &format!("data: signals {json}"))
}

async fn save(Path(outcome): Path<String>) -> Response {
    // Long enough to see that the bar is busy.
    tokio::time::sleep(Duration::from_millis(600)).await;
    signals(if outcome == "ok" {
        r#"{"_cnOk": true}"#
    } else {
        r#"{"_cnError": "The host did not answer."}"#
    })
}

async fn delete(Path(row): Path<u32>) -> Response {
    signals(if row == 1 {
        r#"{"_cnOk": true}"#
    } else {
        r#"{"_cnError": "The volume is in use."}"#
    })
}

async fn repos(Query(query): Query<Vec<(String, String)>>) -> Response {
    let wanted = query.iter().find(|(key, _)| key == "q").map(|(_, q)| q);
    let options = if wanted.is_some_and(|q| q.starts_with("web")) {
        ComboboxOptions::new().option("8", "acme/web")
    } else {
        ComboboxOptions::new().option("7", "acme/api")
    };
    event(
        "datastar-patch-elements",
        &format!(
            "data: selector #repo\ndata: mode inner\ndata: elements {}",
            options.render().into_string()
        ),
    )
}

async fn secret(Path(outcome): Path<String>) -> Response {
    if outcome == "ok" {
        SECRET.into_response()
    } else {
        axum::http::StatusCode::FORBIDDEN.into_response()
    }
}

/// Serves the pages on a thread of its own and opens the one called `name`.
struct Browser(Page);

impl Browser {
    fn open(name: &str) -> Self {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let url = format!("http://{}/p/{name}", listener.local_addr().unwrap());
        let asset = |kind: &'static str, body: &'static str| {
            get(move || async move { ([(header::CONTENT_TYPE, kind)], body) })
        };
        let router = Router::new()
            .route("/p/{name}", get(page))
            .route("/app.css", asset("text/css", &BUNDLE.css))
            .route("/app.js", asset("text/javascript", &BUNDLE.js))
            .route(
                "/datastar.js",
                asset(
                    "text/javascript",
                    include_str!("datastar/datastar-1.0.5.js"),
                ),
            )
            .route("/save/{outcome}", post(save))
            .route("/delete/{row}", post(delete))
            .route("/repos", get(repos))
            .route("/secret/{outcome}", post(secret));
        std::thread::spawn(move || runtime.block_on(async { axum::serve(listener, router).await }));
        let mut page = Page::open(&find(None).unwrap()).unwrap();
        page.viewport(390, 800, None).unwrap();
        page.goto(&url).unwrap();
        Self(page)
    }

    fn eval(&mut self, expression: &str) -> serde_json::Value {
        self.0.eval(expression).unwrap()
    }

    /// Waits until `expression` is true.
    fn until(&mut self, expression: &str) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.eval(expression) != true {
            assert!(Instant::now() < deadline, "never true: {expression}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Focuses `selector` and replaces its text by typing.
    fn write(&mut self, selector: &str, text: &str) {
        self.eval(&format!(
            "(e => {{ e.focus(); e.select(); }})(document.querySelector('{selector}'))"
        ));
        self.0
            .call("Input.insertText", &json!({ "text": text }))
            .unwrap();
    }

    fn press(&mut self, key: Key) {
        self.0.press(key).unwrap();
    }
}

const SHOWN: &str = "(f => getComputedStyle(document.querySelector(f + ' .cn-save-panel'))\
                     .display !== 'none')";

#[test]
fn two_save_bars_on_one_page_keep_their_own_changes_errors_and_baseline() {
    let mut browser = Browser::open("save");
    let shown = |b: &mut Browser| b.eval(&format!("['#first', '#second'].map({SHOWN})"));
    assert_eq!(shown(&mut browser), json!([false, false]));

    browser.write("#name", "web");
    browser.until(&format!("{SHOWN}('#first')"));
    assert_eq!(shown(&mut browser), json!([true, false]));
    assert_eq!(
        browser.eval("document.querySelector('#first .cn-save-count').textContent"),
        "1 change"
    );
    browser.eval("document.querySelector('#first [type=reset]').click()");
    browser.until(&format!("!{SHOWN}('#first')"));
    assert_eq!(browser.eval("document.querySelector('#name').value"), "api");

    browser.write("#name", "web");
    browser.write("#host", "smtp");
    browser.press(Key::Enter);
    browser.until("!document.querySelector('#second [role=alert]').hidden");
    let state = "['#first', '#second'].map(f => [\
                 document.querySelector(f + ' [role=alert]').textContent.trim(), \
                 document.querySelector(f + ' input').value])";
    assert_eq!(
        browser.eval(state),
        json!([["", "web"], ["The host did not answer.", "smtp"]])
    );
    assert_eq!(shown(&mut browser), json!([true, true]));

    browser.eval("document.querySelector('#first [type=submit]').click()");
    let save = "(b => [b.disabled, b.textContent])\
                (document.querySelector('#first [type=submit]'))";
    browser.until("document.querySelector('#first [type=submit]').disabled");
    assert_eq!(browser.eval(save), json!([true, "Saving…"]));
    assert_eq!(
        browser.eval("document.querySelector('#second [type=submit]').disabled"),
        false
    );
    browser.until(&format!("!{SHOWN}('#first')"));
    assert_eq!(browser.eval(save), json!([false, "Save changes"]));
    assert_eq!(shown(&mut browser), json!([false, true]));

    // The saved value is the new baseline; the other form still has its old one.
    browser.eval("document.querySelector('#second [type=reset]').click()");
    browser.until(&format!("!{SHOWN}('#second')"));
    assert_eq!(browser.eval(state), json!([["", "web"], ["", "mail"]]));
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn one_confirm_dialog_takes_each_rows_name_and_waits_for_it_to_be_typed() {
    let mut browser = Browser::open("confirm");
    let dialog = "document.querySelector('#delete-volume')";
    let submit = "document.querySelector('[form=delete-volume-form]').disabled";
    let typed = "#delete-volume-typed";

    browser.eval("document.querySelector('#row-1').click()");
    browser.until(&format!("{dialog}.open"));
    assert_eq!(browser.eval("document.activeElement.textContent"), "Cancel");
    assert_eq!(
        browser.eval(&format!("{dialog}.querySelector('label').textContent")),
        "Type orders to confirm"
    );
    assert_eq!(browser.eval(submit), true);
    browser.write(typed, "order");
    assert_eq!(browser.eval(submit), true);
    // Enter does not get past a disabled action.
    browser.press(Key::Enter);
    browser.write(typed, "orders");
    assert_eq!(browser.eval(submit), false);
    assert_eq!(browser.eval(&format!("{dialog}.open")), true);
    browser.press(Key::Enter);
    browser.until(&format!("!{dialog}.open"));

    browser.eval("document.querySelector('#row-2').click()");
    browser.until(&format!("{dialog}.open"));
    assert_eq!(
        browser.eval(&format!("document.querySelector('{typed}').value")),
        ""
    );
    browser.write(typed, "orders");
    assert_eq!(browser.eval(submit), true);
    browser.write(typed, "users");
    browser.press(Key::Enter);
    let error = format!("{dialog}.querySelector('[role=alert]')");
    browser.until(&format!("!{error}.hidden"));
    assert_eq!(
        browser.eval(&format!("[{error}.textContent.trim(), {dialog}.open]")),
        json!(["The volume is in use.", true])
    );

    browser.press(Key::Escape);
    browser.until(&format!("!{dialog}.open"));
    browser.eval("document.querySelector('#row-2').click()");
    browser.until(&format!("{dialog}.open"));
    assert_eq!(browser.eval(&format!("{error}.hidden")), true);
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn a_combobox_is_searched_and_picked_from_with_the_keyboard() {
    let mut browser = Browser::open("combo");
    let region = "(e => [e.value, e.getAttribute('aria-expanded'), \
                  document.querySelector('#region').value])\
                  (document.querySelector('#region-input'))";
    let listed = "[...document.querySelectorAll('#region-list [role=option]')]\
                  .map(o => o.textContent)";
    let active = "document.getElementById(document.querySelector('#region-input')\
                  .getAttribute('aria-activedescendant')).textContent";

    browser.press(Key::Tab);
    assert_eq!(browser.eval("document.activeElement.id"), "region-input");
    browser
        .0
        .call("Input.insertText", &json!({ "text": "fin" }))
        .unwrap();
    // The second line is searched too.
    assert_eq!(browser.eval(listed), json!(["HelsinkiFinland"]));
    browser.press(Key::Enter);
    assert_eq!(browser.eval(region), json!(["Helsinki", "false", "hki"]));
    browser.until("document.querySelector('#signal').textContent === 'hki'");

    // Reopened, everything is listed and the picked one is active.
    browser.press(Key::ArrowDown);
    assert_eq!(
        browser.eval(listed),
        json!(["FalkensteinGermany", "HelsinkiFinland", "Ashburn"])
    );
    assert_eq!(browser.eval(active), "HelsinkiFinland");
    browser.press(Key::ArrowDown);
    assert_eq!(browser.eval(active), "Ashburn");
    browser.press(Key::Escape);
    assert_eq!(browser.eval(region), json!(["Helsinki", "false", "hki"]));

    browser.write("#region-input", "zzz");
    assert_eq!(
        browser.eval("document.querySelector('.cn-combobox-empty').textContent"),
        "No matches"
    );
    browser.press(Key::Tab);
    assert_eq!(browser.eval(region), json!(["Helsinki", "false", "hki"]));

    // Options the server searches.
    let found = "[...document.querySelectorAll('#repo-list [role=option]')]\
                 .map(o => o.textContent).join()";
    browser.write("#repo-input", "api");
    browser.until(&format!("{found} === 'acme/api'"));
    browser.press(Key::Enter);
    browser.write("#repo-input", "web");
    browser.until(&format!("{found} === 'acme/web'"));
    // A reply without the picked option does not lose it.
    browser.press(Key::Escape);
    assert_eq!(
        browser.eval(
            "[document.querySelector('#repo').value, document.querySelector('#repo-input').value]"
        ),
        json!(["7", "acme/api"])
    );
    // In a dialog, Escape closes the list and then the dialog.
    browser.eval(
        "(d => { document.body.append(d); d.append(document.querySelector('#region').closest('form') \
         ?? document.querySelector('#region').closest('[data-ui]')); d.showModal(); \
         document.querySelector('#region-input').focus() })(document.createElement('dialog'))",
    );
    let shown = "[document.querySelector('dialog').open, \
                 document.querySelector('#region-input').getAttribute('aria-expanded')]";
    browser.press(Key::ArrowDown);
    assert_eq!(browser.eval(shown), json!([true, "true"]));
    browser.press(Key::Escape);
    assert_eq!(browser.eval(shown), json!([true, "false"]));
    browser.press(Key::Escape);
    assert_eq!(browser.eval(shown), json!([false, "false"]));
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn a_revealed_secret_is_gone_after_hiding_and_copy_works_without_a_clipboard() {
    let mut browser = Browser::open("secret");
    let button = "document.querySelector('[data-cn-secret=\"/secret/ok\"]')";
    let everywhere = "document.documentElement.outerHTML.includes('sk_live') || \
                      [...document.querySelectorAll('input, textarea')]\
                      .some(f => f.value.includes('sk_live'))";
    assert_eq!(browser.eval(everywhere), false);

    browser.eval(&format!("{button}.click()"));
    browser.until("document.querySelector('#key').value !== ''");
    assert_eq!(browser.eval("document.querySelector('#key').value"), SECRET);
    assert_eq!(
        browser.eval(&format!(
            "[{button}.getAttribute('aria-pressed'), {button}.getAttribute('aria-label')]"
        )),
        json!(["true", "Hide API key"])
    );
    browser.eval(&format!("{button}.click()"));
    assert_eq!(browser.eval(everywhere), false);
    assert_eq!(
        browser.eval(&format!("{button}.getAttribute('aria-label')")),
        "Show API key"
    );

    // A refusal says so and shows nothing.
    browser.eval("document.querySelector('[data-cn-secret=\"/secret/denied\"]').click()");
    browser.until("!!document.querySelector('.cn-error:not([hidden])')");
    assert_eq!(browser.eval("document.querySelector('#denied').value"), "");

    // Plain HTTP on another host has no clipboard API.
    browser.eval(
        "Object.defineProperty(navigator, 'clipboard', { value: undefined }); \
         document.addEventListener('copy', () => { const f = document.activeElement; \
         window.copied = f.value.slice(f.selectionStart, f.selectionEnd); })",
    );
    // Copying needs a gesture of the person.
    browser
        .0
        .call(
            "Runtime.evaluate",
            &json!({ "expression": "document.querySelector('[data-cn-copy-value]').click()", "userGesture": true }),
        )
        .unwrap();
    browser.until("window.copied !== undefined");
    assert_eq!(browser.eval("window.copied"), "postgres://db:5432/api");
    assert_eq!(
        browser.eval("document.querySelector('[data-cn-copy-value]').textContent"),
        "Copied"
    );
}

#[test]
fn what_is_unavailable_is_passed_over_and_a_wide_dialog_is_a_sheet_on_a_phone() {
    let mut browser = Browser::open("options");
    browser.eval("document.querySelector('#off-trigger').click()");
    assert_eq!(
        browser.eval("document.querySelector('#off').matches(':popover-open')"),
        false
    );
    // The arrows step over the card that cannot be picked.
    browser.eval("document.querySelector('[value=a]').focus()");
    browser.press(Key::ArrowDown);
    assert_eq!(
        browser.eval("document.querySelector(':checked').value"),
        "c"
    );

    let open = "document.querySelector('#wide').showModal()";
    // Left, right and bottom edge, once the entrance has finished.
    let edges = "(async d => { await Promise.all(d.getAnimations().map(a => a.finished)); \
                 const r = d.getBoundingClientRect(); \
                 return [Math.round(r.left), Math.round(r.width), Math.round(innerHeight - r.bottom)]; \
                 })(document.querySelector('#wide'))";
    browser.eval(open);
    assert_eq!(browser.eval(edges), json!([0, 390, 0]));
    browser.0.viewport(1200, 800, None).unwrap();
    let wide = browser.eval(edges);
    assert_eq!((&wide[0], &wide[1]), (&json!(220), &json!(760)), "{wide}");
}
