//! The save bar, the confirm dialog, the combobox, the copy and secret fields,
//! unavailable options, the wide dialog, the multi-select, the date range, the one time code
//! and the data table, in a real browser with Datastar and a server that answers as an app's would.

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
use chadcn_components::checkbox_group::CheckboxGroup;
use chadcn_components::choice::Checkbox;
use chadcn_components::choice::{RadioCard, RadioCards};
use chadcn_components::combobox::{Combobox, ComboboxOptions};
use chadcn_components::confirm_dialog::ConfirmDialog;
use chadcn_components::data_table::DataTable;
use chadcn_components::date_range::DateRange;
use chadcn_components::dialog::Dialog;
use chadcn_components::field::{CopyField, Input, SecretField};
use chadcn_components::log_view::{Level, LogLine, LogView};
use chadcn_components::menu::{Item, Menu};
use chadcn_components::multi_select::MultiSelect;
use chadcn_components::one_time_code::OneTimeCode;
use chadcn_components::permission_grid::PermissionGrid;
use chadcn_components::save_bar::SaveBar;
use chadcn_components::schedule_field::ScheduleField;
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

fn many_page() -> Markup {
    html! {
        form #many {
            (MultiSelect::new(Label("Regions"), "regions").required().flag("data-bind:regions")
                .option("fsn", "Falkenstein").option("hki", "Helsinki").option("ash", "Ashburn"))
            (DateRange::new(Label("Period"), "from", "to").signals("from", "to")
                .value("2026-03-09", "2026-03-15").max("2026-04-10")
                .preset("February", "2026-02-01", "2026-02-28"))
            (OneTimeCode::new(Label("Code"), "code"))
        }
        output #signals data-text="[$regions, $from, $to].join()" {}
        button #set data-on:click="$regions = ['ash']; $from = '2025-12-30'; $to = '2026-01-02'" { "Set" }
        (["1", "2", "3", "4"].into_iter().fold(
            DataTable::new(Id::new("apps"), Label("Apps")).column("Name")
                .bulk("/bulk", html! { (Button::new("Delete").submit()) }),
            |table, key| table.row(key, Label(key), [html! { (key) }])))
    }
}

fn ticks_page() -> Markup {
    let tick =
        |label, name: &'static str| Checkbox::new(Label(label), name).attr("data-bind", name);
    html! {
        form #ticks {
            (CheckboxGroup::new(Label("Events"), "events")
                .section("Deploys").option(tick("Deployed", "ok")).option(tick("Failed", "bad"))
                .section("Servers").option(tick("Down", "down")).option(tick("Lost", "lost").disabled(true)))
            (PermissionGrid::new(Label("Permissions")).action("View").action("Delete")
                .row("Apps", [Some(tick("View apps", "va")), Some(tick("Delete apps", "da"))])
                .row("Logs", [Some(tick("View logs", "vl")), None]))
        }
        output #signals data-text="[$ok, $bad, $down, $lost, $va, $da, $vl].map(Number).join('')" {}
        button #set data-on:click="$ok = false; $va = false" { "Set" }
    }
}

fn menu_page() -> Markup {
    let edit = Id::new("edit-app");
    // An app marks the item busy as its request starts, within the click itself.
    let busy = "el.setAttribute('aria-disabled', 'true')";
    html! {
        (Menu::new(Id::new("actions"), Label("App actions"))
            .item(Item::button("Edit").opens(edit).attr("data-on:click", busy))
            .item(Item::button("Move").opens(edit).disabled(true))
            .item(Item::button("Restart")))
        (Dialog::new(edit, "Edit app").body(html! { "Name" }))
    }
}

fn schedule_page() -> Markup {
    html! {
        form #schedule {
            (ScheduleField::new(Label("Backups"), "cron").value("0 3 * * *").flag("data-bind:cron"))
        }
        output #signals data-text="$cron" {}
        button #set data-on:click="$cron = '30 4 * * 1-5'" { "Set" }
    }
}

fn logs_page() -> Markup {
    let quiet: Vec<String> = (0..40).map(|n| format!("request {n}")).collect();
    html! {
        div data-signals="{ended: false}" {
            (LogView::new(Id::new("log"), Label("Build log")).title("Build log").tools()
                .attr("data-attr:data-cn-ended", "$ended")
                .lines(quiet.iter().map(|q| LogLine::new(q).level(Level::Debug)))
                .line(LogLine::new("Compiling api"))
                .line(LogLine::new("unused Port").level(Level::Warn))
                .line(LogLine::new("port taken").level(Level::Error)))
            button #end data-on:click="$ended = true" { "End" }
        }
        template #next {
            (LogLine::new("late detail").level(Level::Debug))
            (LogLine::new("late failure on a port").level(Level::Error))
        }
    }
}

async fn page(Path(name): Path<String>) -> Html<String> {
    let body = match name.as_str() {
        "save" => save_page(),
        "confirm" => confirm_page(),
        "combo" => combo_page(),
        "options" => options_page(),
        "many" => many_page(),
        "ticks" => ticks_page(),
        "schedule" => schedule_page(),
        "logs" => logs_page(),
        "menu" => menu_page(),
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

const SIGNALS: &str = "document.querySelector('#signals').textContent";

#[test]
fn a_multi_select_ticks_by_keyboard_and_follows_its_signal() {
    let mut browser = Browser::open("many");
    let tags = "[...document.querySelectorAll('.cn-multi-tag')].map(t => t.textContent).join()";
    let valid = "document.querySelector('#regions-input').validity.valid";
    browser.until(&format!("{SIGNALS}.endsWith('2026-03-15')"));
    assert_eq!(browser.eval(valid), false);

    browser.write("#regions-input", "helsi");
    browser.press(Key::Enter);
    browser.until(&format!("{SIGNALS}.startsWith('hki,')"));
    // The list stays open on what was ticked; the next one is below it.
    browser.press(Key::ArrowDown);
    browser.press(Key::Enter);
    browser.until(&format!("{SIGNALS}.startsWith('hki,ash,')"));
    assert_eq!(browser.eval(tags), "Helsinki,Ashburn");
    assert_eq!(browser.eval(valid), true);
    assert_eq!(
        browser.eval("new FormData(document.querySelector('#many')).getAll('regions').join()"),
        "hki,ash"
    );
    browser.eval("document.querySelector('.cn-multi-remove').click()");
    assert_eq!(browser.eval(tags), "Ashburn");
    assert_eq!(
        browser.eval("document.querySelector('[data-ui=multi-select] [role=status]').textContent"),
        "Helsinki removed"
    );
    browser.eval("document.querySelector('.cn-multi-remove').click()");
    browser.eval("document.querySelector('#set').click()");
    browser.until(&format!("{tags} === 'Ashburn'"));
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn a_date_range_is_picked_in_either_order_within_its_limits() {
    let mut browser = Browser::open("many");
    let says = "document.querySelector('#from-range').textContent";
    let day = |iso: &str| format!("document.querySelector('[data-cn-day=\"{iso}\"]')");
    browser.eval(
        "window.changes = 0; document.querySelector('[data-ui=date-range]')\
         .addEventListener('change', () => changes++)",
    );
    browser.until(&format!("{SIGNALS}.endsWith('2026-03-15')"));

    browser.eval("document.querySelector('#from-trigger').click()");
    browser.until("document.activeElement.dataset.cnDay === '2026-03-09'");
    browser.eval(&format!("{}.click()", day("2026-03-20")));
    assert_eq!(browser.eval("changes"), 0);
    browser.eval(&format!("{}.click()", day("2026-03-02")));
    browser.until(&format!("{SIGNALS} === ',2026-03-02,2026-03-20'"));
    assert_eq!(browser.eval(says), "2 Mar – 20 Mar 2026");
    assert_eq!(browser.eval("changes"), 1);

    browser.eval("document.querySelector('#from-trigger').click()");
    browser.until("document.activeElement.dataset.cnDay === '2026-03-02'");
    browser.eval("document.querySelector('[data-cn-turn=\"1\"]').click()");
    assert_eq!(
        browser.eval(&format!(
            "[{}.disabled, {}.disabled]",
            day("2026-04-10"),
            day("2026-04-11")
        )),
        json!([false, true])
    );
    browser.eval("document.querySelector('.cn-range-preset').click()");
    assert_eq!(browser.eval(says), "1 Feb – 28 Feb 2026");

    browser.eval("document.querySelector('#set').click()");
    browser.until(&format!("{says} === '30 Dec 2025 – 2 Jan 2026'"));
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn a_pasted_code_keeps_only_its_digits() {
    let mut browser = Browser::open("many");
    browser.write("#code", "123 4-56");
    assert_eq!(
        browser.eval("document.querySelector('#code').value"),
        "123456"
    );
}

#[test]
fn rows_are_selected_all_between_and_none() {
    let mut browser = Browser::open("many");
    let sent = "(f => [new FormData(f).getAll('selected').join(), \
                f.querySelector('[role=status]').textContent, \
                document.querySelector('[data-cn-all]').indeterminate])\
                (document.querySelector('#apps-selection'))";
    let click = |key: &str, shift: bool| {
        format!(
            "document.querySelector('#apps [value=\"{key}\"]')\
             .dispatchEvent(new MouseEvent('click', {{ bubbles: true, shiftKey: {shift} }}))"
        )
    };
    browser.eval(&click("2", false));
    browser.eval(&click("4", true));
    assert_eq!(browser.eval(sent), json!(["2,3,4", "3 selected", true]));
    browser.eval("document.querySelector('[data-cn-all]').click()");
    assert_eq!(browser.eval(sent), json!(["1,2,3,4", "4 selected", false]));
    browser.eval("document.querySelector('[data-cn-none]').click()");
    assert_eq!(browser.eval(sent), json!(["", "", false]));
}

#[test]
fn a_tick_for_several_ticks_those_that_can_change_and_follows_them() {
    let mut browser = Browser::open("ticks");
    // Each "all" as 1, 0 or - for mixed: all events, deploys, servers, View, Delete.
    let all = "[...document.querySelectorAll('[data-cn-all]')].map(b => b.indeterminate ? '-' : Number(b.checked)).join('')";
    let click = |name: &str| format!("document.querySelector('[aria-label=\"{name}\"]').click()");
    browser.until(&format!("{SIGNALS} === '0000000'"));
    assert_eq!(browser.eval(all), "00000");

    browser.eval(&click("Deploys: all"));
    browser.until(&format!("{SIGNALS} === '1100000'"));
    assert_eq!(browser.eval(all), "-1000");
    browser.eval(&click("Select all: Events"));
    browser.until(&format!("{SIGNALS} === '1110000'"));
    assert_eq!(browser.eval(all), "11100");
    assert_eq!(
        browser.eval("document.querySelector('.cn-checks-count').textContent"),
        "3 of 4 selected"
    );
    browser.eval(&click("View: all"));
    browser.until(&format!("{SIGNALS} === '1110101'"));
    assert_eq!(browser.eval(all), "11110");

    browser.eval("document.querySelector('#set').click()");
    browser.until(&format!("{SIGNALS} === '0110001'"));
    browser.until(&format!("{all} === '--1-0'"));
    assert_eq!(
        browser.eval("[...new FormData(document.querySelector('#ticks')).keys()].join()"),
        "bad,down,vl"
    );
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn a_schedule_is_written_as_cron_and_read_back() {
    let mut browser = Browser::open("schedule");
    let shown = "[...document.querySelectorAll('.cn-sched select, .cn-sched input')]\
                 .filter(e => e.getClientRects().length)\
                 .map(e => e.type === 'checkbox' ? Number(e.checked) : e.value).join(' ')";
    let pick = |name: &str, value: &str| {
        format!(
            "(e => {{ e.value = '{value}'; e.dispatchEvent(new Event('input', {{ bubbles: true }})) }})\
             (document.querySelector('[data-cn-sched=\"{name}\"]'))"
        )
    };
    let day =
        |value: u8| format!("document.querySelector('.cn-sched-day [value=\"{value}\"]').click()");
    browser.until(&format!("{SIGNALS} === '0 3 * * *'"));
    assert_eq!(browser.eval(shown), "daily 03:00");

    browser.eval(&pick("time", "21:05"));
    browser.until(&format!("{SIGNALS} === '5 21 * * *'"));
    browser.eval(&pick("repeat", "monthly"));
    browser.until(&format!("{SIGNALS} === '5 21 1 * *'"));
    browser.eval(&pick("repeat", "hours"));
    browser.eval(&pick("hours", "6"));
    browser.until(&format!("{SIGNALS} === '0 */6 * * *'"));
    browser.eval(&pick("repeat", "minutes"));
    browser.eval(&pick("minutes", "15"));
    browser.until(&format!("{SIGNALS} === '*/15 * * * *'"));

    browser.eval(&pick("repeat", "weekly"));
    browser.until(&format!("{SIGNALS} === '5 21 * * 1'"));
    browser.eval(&day(0));
    browser.until(&format!("{SIGNALS} === '5 21 * * 1,0'"));
    // Without a day there is no schedule to write, and the form says so.
    browser.eval(&day(0));
    browser.eval(&day(1));
    let valid = "document.querySelector('#schedule').checkValidity()";
    assert_eq!(browser.eval(valid), false);
    assert_eq!(browser.eval(SIGNALS), "5 21 * * 1");

    browser.eval(&pick("repeat", "off"));
    browser.until(&format!("{SIGNALS} === ''"));
    assert_eq!(browser.eval(valid), true);

    browser.eval("document.querySelector('#set').click()");
    browser.until(&format!("{shown} === 'weekly 1 1 1 1 1 0 0 04:30'"));
    for (cron, says) in [
        ("* * * * *", "minutes 1"),
        ("7 * * * *", "hours 1 7"),
        ("0 4 * * 7", "weekly 0 0 0 0 0 0 1 04:00"),
        ("0 4 31 * *", "custom 0 4 31 * *"),
        ("0 4 1 * 1", "custom 0 4 1 * 1"),
        ("*/7 * * * *", "custom */7 * * * *"),
        ("0 25 * * *", "custom 0 25 * * *"),
        ("0 0 3 * * *", "custom 0 0 3 * * *"),
    ] {
        browser.eval(&format!(
            "(e => {{ e.value = '{cron}'; document.dispatchEvent(new Event('reset')) }})(document.querySelector('#cron'))"
        ));
        browser.until(&format!("{shown} === '{says}'"));
    }
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}

#[test]
fn a_menu_item_that_turns_busy_in_its_click_still_opens_its_dialog() {
    let mut browser = Browser::open("menu");
    let open = "document.querySelector('#edit-app').open";
    let click = |at: u8| {
        format!(
            "document.querySelector('#actions-trigger').click(); \
             document.querySelectorAll('#actions [role=menuitem]')[{at}].click()"
        )
    };
    browser.eval(&click(1));
    assert_eq!(browser.eval(open), false);
    browser.eval("document.querySelector('#actions').hidePopover()");

    browser.eval(&click(2));
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());

    browser.eval(&click(0));
    browser.until(open);
    assert_eq!(
        browser.eval("document.querySelector('#actions').matches(':popover-open')"),
        false
    );
}

#[test]
fn log_tools_filter_search_copy_and_follow_while_lines_arrive() {
    let mut browser = Browser::open("logs");
    const SHOWN: &str = "[...document.querySelectorAll('.cn-log-line')]\
        .filter(l => l.checkVisibility()).map(l => l.lastChild.textContent).join()";
    const AT_END: &str = "(l => l.scrollHeight - l.scrollTop - l.clientHeight < 8)\
        (document.querySelector('#log'))";
    const FOLLOW: &str = "document.querySelector('[data-cn-log-follow]').checked";
    const APPEND: &str = "document.querySelector('#log').append(document.querySelector('#next').content.cloneNode(true))";
    let level = |b: &mut Browser, level: &str| {
        b.eval(&format!(
            "document.querySelector('.cn-segment-input[value={level}]').click()"
        ));
    };
    browser.until(AT_END);

    level(&mut browser, "warn");
    assert_eq!(browser.eval(SHOWN), "unused Port,port taken");
    browser.eval(APPEND);
    browser.until(&format!(
        "{SHOWN} === 'unused Port,port taken,late failure on a port'"
    ));
    browser.write(".cn-search-input", "PORT T");
    browser.until(&format!("{SHOWN} === 'port taken'"));

    browser.eval("navigator.clipboard.writeText = async (text) => { window.copied = text }");
    browser.eval("document.querySelector('[data-cn-log-copy]').click()");
    browser.until("window.copied === 'error port taken'");

    browser.write(".cn-search-input", "nothing says this");
    browser.until("document.querySelector('.cn-log-none').checkVisibility()");
    browser.eval("(e => { e.value = ''; e.dispatchEvent(new Event('input', { bubbles: true })) })(document.querySelector('.cn-search-input'))");
    level(&mut browser, "all");
    browser.until("!document.querySelector('.cn-log-none').checkVisibility()");
    browser.until(AT_END);

    browser.eval("document.querySelector('#log').scrollTop = 0");
    browser.until(&format!("!{FOLLOW}"));
    browser.eval(APPEND);
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(browser.eval("document.querySelector('#log').scrollTop"), 0);
    browser.eval("document.querySelector('[data-cn-log-follow]').click()");
    browser.until(AT_END);
    assert_eq!(browser.eval(FOLLOW), true);

    let says = "document.querySelector('.cn-log-live').textContent";
    assert_eq!(browser.eval(says), "Live");
    browser.eval("document.querySelector('#end').click()");
    browser.until(&format!("{says} === 'Ended'"));
    assert_eq!(browser.0.console_errors(), Vec::<String>::new());
}
