//! What each component renders: the accessibility contract, escaping and forwarding.

use chadcn::{Attributes, Id, Label};
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::button::{Button, IconButton, Variant};
use chadcn_components::card::Card;
use chadcn_components::choice::{Checkbox, RadioCards, Segmented, Switch};
use chadcn_components::date_picker::DayPicker;
use chadcn_components::dialog::Dialog;
use chadcn_components::empty_state::EmptyState;
use chadcn_components::field::{Input, InputKind, PasswordField, SelectField, TextArea};
use chadcn_components::file_drop::FileDrop;
use chadcn_components::menu::{Item, Menu};
use chadcn_components::search_field::SearchField;
use chadcn_components::slider::Slider;
use chadcn_components::stepper::Stepper;
use chadcn_components::table::{Column, Table};
use chadcn_components::tabs::{LinkTabs, TabPanels};
use chadcn_components::toast::{Toast, ToastRegion, Tone as ToastTone};
use chadcn_components::tooltip::Tooltip;
use chadcn_components::{icon, toast};
use maud::{Render, html};

const EVIL: &str = "\"><script>alert(1)</script>";

fn text(component: &impl Render) -> String {
    component.render().into_string()
}

#[test]
fn a_button_renders_its_variant_state_and_forwarded_attributes() {
    assert_eq!(
        text(
            &Button::new("Save")
                .variant(Variant::Primary)
                .submit()
                .attr("data-on:click", "$a = 'b'")
        ),
        "<button data-ui=\"button\" type=\"submit\" class=\"cn-button cn-button-primary\" \
         data-on:click=\"$a = 'b'\"><span>Save</span></button>"
    );
    assert_eq!(
        text(&Button::new("Save").loading(true)),
        "<button data-ui=\"button\" type=\"button\" aria-busy=\"true\" disabled \
         class=\"cn-button cn-button-secondary\"><span>Save</span></button>"
    );
}

#[test]
fn a_disabled_link_button_cannot_be_followed() {
    assert!(text(&Button::link("Logs", "/logs")).contains("<a data-ui=\"button\" href=\"/logs\""));
    let off = text(&Button::link("Logs", "/logs").disabled(true));
    assert!(!off.contains("href"), "{off}");
    assert!(off.contains("aria-disabled=\"true\""), "{off}");
}

#[test]
fn an_icon_button_is_named_and_its_icon_hidden() {
    let html = text(&IconButton::new(Label("Delete"), icon::TRASH).opens(Id::new("d")));
    assert!(html.contains("aria-label=\"Delete\""), "{html}");
    assert!(html.contains("aria-hidden=\"true\""), "{html}");
    assert!(
        html.contains("command=\"show-modal\" commandfor=\"d\""),
        "{html}"
    );
}

#[test]
fn a_field_ties_label_help_and_error_to_its_control() {
    let html = text(
        &Input::new(Label("Email"), "email")
            .kind(InputKind::Email)
            .value("a@b")
            .help("Work address.")
            .error("Not an address.")
            .required(),
    );
    for part in [
        "<label for=\"email\" class=\"cn-label\">Email</label>",
        "id=\"email\" name=\"email\" type=\"email\" value=\"a@b\"",
        "aria-describedby=\"email-help email-error\"",
        "aria-invalid=\"true\" required",
        "id=\"email-help\"",
        "id=\"email-error\" role=\"alert\"",
    ] {
        assert!(html.contains(part), "missing {part} in {html}");
    }
    let plain = text(&Input::new(Label("Name"), "name").error(None));
    assert!(!plain.contains("aria-"), "{plain}");
}

#[test]
fn a_password_field_has_no_value_and_a_named_reveal_button() {
    let html = text(&PasswordField::new(Label("Password"), "pw").new_password());
    assert!(!html.contains("value="), "{html}");
    assert!(html.contains("autocomplete=\"new-password\""), "{html}");
    assert!(
        html.contains("aria-label=\"Show password\" aria-pressed=\"false\""),
        "{html}"
    );
}

#[test]
fn a_textarea_keeps_a_leading_newline_and_select_marks_the_choice() {
    let area = text(&TextArea::new(Label("Key"), "key").value("\nabc"));
    assert!(area.contains(">\n\nabc</textarea>"), "{area}");
    let select = text(
        &SelectField::new(Label("Region"), "region")
            .option("eu", "Europe")
            .option("us", "US")
            .selected("eu"),
    );
    assert!(
        select.contains("<option value=\"eu\" selected>Europe</option>"),
        "{select}"
    );
    assert!(
        select.contains("<option value=\"us\">US</option>"),
        "{select}"
    );
}

#[test]
fn choices_are_native_inputs() {
    let check = text(
        &Checkbox::new(Label("Back up"), "backup")
            .checked(true)
            .help("Daily."),
    );
    assert!(
        check.contains("type=\"checkbox\" aria-describedby=\"backup-help\" checked"),
        "{check}"
    );
    assert!(!check.contains("role="), "{check}");
    let switch = text(&Switch::new(Label("HTTPS"), "https"));
    assert!(switch.contains("role=\"switch\""), "{switch}");
    let cards = text(
        &RadioCards::new(Label("Source"), "source")
            .card("git", "Git", "Build on push.")
            .card("image", "Image", "Run it.")
            .selected("image")
            .attr("data-bind:source", ""),
    );
    assert!(
        cards.contains("<legend class=\"cn-label\">Source</legend>"),
        "{cards}"
    );
    assert_eq!(cards.matches("data-bind:source").count(), 2, "{cards}");
    assert_eq!(cards.matches(" checked").count(), 1, "{cards}");
}

#[test]
fn a_dialog_is_named_guarded_and_closes_by_command() {
    let html = text(
        &Dialog::new(Id::new("del"), "Delete?")
            .description("Gone for good.")
            .body(html! { "body" }),
    );
    assert!(
        html.starts_with("<dialog data-ui=\"dialog\" id=\"del\" closedby=\"any\""),
        "{html}"
    );
    assert!(
        html.contains("aria-labelledby=\"del-title\" aria-describedby=\"del-description\""),
        "{html}"
    );
    assert!(
        html.contains("aria-label=\"Close\" command=\"close\" commandfor=\"del\""),
        "{html}"
    );
    assert!(html.contains("data-cn-discard"), "{html}");
    assert!(html.contains("value=\"keep\" autofocus"), "{html}");
    let free = text(&Dialog::new(Id::new("p"), "Search").unguarded());
    assert!(!free.contains("data-cn-discard"), "{free}");
}

#[test]
fn a_menu_names_its_trigger_and_menu() {
    let html = text(
        &Menu::new(Id::new("m"), Label("Actions"))
            .item(Item::link("Open", "/a"))
            .separator()
            .item(Item::button("Delete").danger().opens(Id::new("del"))),
    );
    assert!(
        html.contains("popovertarget=\"m\" aria-haspopup=\"menu\" aria-expanded=\"false\""),
        "{html}"
    );
    assert!(
        html.contains("id=\"m\" role=\"menu\" aria-labelledby=\"m-trigger\" popover=\"auto\""),
        "{html}"
    );
    assert!(html.contains("role=\"separator\""), "{html}");
    assert!(
        html.contains("command=\"show-modal\" commandfor=\"del\""),
        "{html}"
    );
}

#[test]
fn tabs_are_links_or_the_aria_pattern() {
    let links = text(
        &LinkTabs::new(Label("App"))
            .current("A", "/a")
            .tab("B", "/b"),
    );
    assert_eq!(links.matches("aria-current=\"page\"").count(), 1, "{links}");
    assert!(!links.contains("role=\"tab\""), "{links}");
    let panels = text(
        &TabPanels::new(Id::new("t"), Label("Settings"))
            .panel("A", html! { "a" })
            .panel("B", html! { "b" })
            .selected(1),
    );
    assert!(
        panels.contains(
            "id=\"t-tab-0\" aria-controls=\"t-panel-0\" aria-selected=\"false\" tabindex=\"-1\""
        ),
        "{panels}"
    );
    assert!(
        panels.contains("aria-labelledby=\"t-tab-0\" tabindex=\"0\" hidden"),
        "{panels}"
    );
    assert!(
        panels.contains("aria-labelledby=\"t-tab-1\" tabindex=\"0\" class=\"cn-tab-panel\">b"),
        "{panels}"
    );
}

#[test]
#[should_panic(expected = "chadcn tab-panels `t`: selected(2) but there are 1 panels")]
fn selecting_a_missing_panel_says_how_to_fix_it() {
    text(
        &TabPanels::new(Id::new("t"), Label("T"))
            .panel("A", html! {})
            .selected(2),
    );
}

#[test]
fn a_table_has_a_caption_scoped_headers_and_a_focusable_region() {
    let html = text(
        &Table::new(Label("Deploys"))
            .column("Commit")
            .column(Column::new("Time").numeric())
            .row([html! { "a1" }, html! { "4s" }]),
    );
    assert!(
        html.contains("role=\"region\" aria-label=\"Deploys\" tabindex=\"0\""),
        "{html}"
    );
    assert!(
        html.contains("<caption class=\"cn-sr\">Deploys</caption>"),
        "{html}"
    );
    assert!(
        html.contains("<th class=\"cn-numeric\" scope=\"col\">Time</th>")
            || html.contains("<th scope=\"col\" class=\"cn-numeric\">Time</th>"),
        "{html}"
    );
    assert!(html.contains("<td class=\"cn-numeric\">4s</td>"), "{html}");
}

#[test]
#[should_panic(expected = "chadcn table `T`: a row has 1 cells for 2 columns")]
fn a_short_row_is_rejected() {
    let _ = Table::new(Label("T"))
        .column("a")
        .column("b")
        .row([html! {}]);
}

#[test]
fn a_danger_toast_stays_and_interrupts() {
    let danger = text(&Toast::new("Failed").tone(ToastTone::Danger));
    assert!(danger.contains("role=\"alert\""), "{danger}");
    assert!(!danger.contains("data-cn-timeout"), "{danger}");
    let fine = text(&Toast::new("Saved"));
    assert!(
        fine.contains("role=\"status\" data-cn-timeout=\"6000\""),
        "{fine}"
    );
}

/// Every component that takes text, given text that would break out of markup.
#[test]
fn user_text_is_always_escaped() {
    let all = [
        text(&Button::new(EVIL).attr("title", EVIL).class(EVIL)),
        text(&Button::link("x", EVIL)),
        text(&IconButton::new(Label(EVIL), icon::X)),
        text(
            &Input::new(Label(EVIL), EVIL)
                .value(EVIL)
                .placeholder(EVIL)
                .help(EVIL)
                .error(EVIL),
        ),
        text(&PasswordField::new(Label(EVIL), EVIL)),
        text(&TextArea::new(Label(EVIL), EVIL).value(EVIL)),
        text(&SelectField::new(Label(EVIL), EVIL).option(EVIL, EVIL)),
        text(&Checkbox::new(Label(EVIL), EVIL).value(EVIL).help(EVIL)),
        text(&RadioCards::new(Label(EVIL), EVIL).card(EVIL, EVIL, EVIL)),
        text(&Dialog::new(Id::new(EVIL), EVIL).description(EVIL)),
        text(
            &Menu::new(Id::new(EVIL), Label(EVIL))
                .heading(EVIL)
                .item(Item::link(EVIL, EVIL)),
        ),
        text(&LinkTabs::new(Label(EVIL)).tab(EVIL, EVIL)),
        text(&TabPanels::new(Id::new(EVIL), Label(EVIL)).panel(EVIL, html! {})),
        text(&Card::new().title(EVIL).description(EVIL)),
        text(&Badge::new(EVIL).tone(Tone::Danger)),
        text(&Table::new(Label(EVIL)).column(EVIL)),
        text(&ToastRegion::new().toast(toast::Toast::new(EVIL).description(EVIL))),
        text(&EmptyState::new(EVIL).description(EVIL)),
        text(&Tooltip::new(Id::new(EVIL), EVIL, html! {})),
    ];
    for html in all {
        assert!(!html.contains("<script>"), "{html}");
    }
}

#[test]
fn a_search_field_is_named_and_escapes_what_was_searched() {
    let html = text(
        &SearchField::new(Label("Search logs"), "q")
            .value(EVIL)
            .attr("data-bind", "q"),
    );
    assert!(
        html.contains("<span class=\"cn-sr\">Search logs</span>"),
        "{html}"
    );
    assert!(html.contains("name=\"q\" type=\"search\""), "{html}");
    assert!(!html.contains("<script>"), "{html}");
    assert!(html.contains("data-bind=\"q\">"), "{html}");
}

#[test]
fn a_file_drop_is_named_by_its_label_and_described_by_the_rest() {
    let html = text(
        &FileDrop::new(Label("Drop compose.yml here"), "compose")
            .accept(".yml")
            .error("No services."),
    );
    for part in [
        "type=\"file\" accept=\".yml\" aria-labelledby=\"compose-label\"",
        "aria-describedby=\"compose-hint compose-chosen compose-error\"",
        "id=\"compose-label\" class=\"cn-drop-title\">Drop compose.yml here</span>",
        "role=\"status\"",
    ] {
        assert!(html.contains(part), "{part} missing in {html}");
    }
}

#[test]
fn a_segmented_control_always_has_one_option_picked() {
    let control = |selected| {
        text(
            &Segmented::new(Label("Range"), "range")
                .option("1h", "1 h")
                .option("7d", "7 d")
                .selected(selected),
        )
    };
    let html = control("7d");
    assert!(html.contains("value=\"7d\" checked"), "{html}");
    assert_eq!(html.matches(" checked").count(), 1, "{html}");
    let html = control("never");
    assert!(html.contains("value=\"1h\" checked"), "{html}");
}

#[test]
fn a_day_picker_offers_only_its_days_in_a_monday_first_month() {
    let html = text(
        &DayPicker::new(Label("Day"), "day")
            .day("2026-12-02")
            .day("2028-02-29")
            .selected("2026-12-02"),
    );
    // December 2026 starts on a Tuesday: one empty cell before the 1st.
    assert!(
        html.contains("<tbody><tr><td></td><td><span class=\"cn-day-off\" aria-disabled=\"true\">1</span></td><td><label class=\"cn-day\">"),
        "{html}"
    );
    assert_eq!(html.matches("type=\"radio\"").count(), 2, "{html}");
    assert!(
        html.contains("value=\"2026-12-02\" aria-label=\"2 December 2026\" checked"),
        "{html}"
    );
    assert!(html.contains("aria-label=\"29 February 2028\""), "{html}");
    // Only the month that is not picked is turned away.
    assert_eq!(html.matches("data-cn-off").count(), 1, "{html}");
}

#[test]
fn a_day_picker_leaves_out_what_is_not_a_date() {
    let html = text(
        &DayPicker::new(Label("Day"), "day")
            .day("2026-02-29")
            .day("2026-02-28"),
    );
    assert!(html.contains("value=\"2026-02-28\""), "{html}");
    assert!(!html.contains("2026-02-29"), "{html}");
}

#[test]
fn a_slider_shows_the_value_the_browser_will_hold() {
    let slider = |value| {
        text(
            &Slider::new(Label("Memory"), "memory")
                .min(64)
                .max(1000)
                .step(64)
                .value(value)
                .unit("MB"),
        )
    };
    for (given, held) in [(500, "512"), (0, "64"), (5000, "960")] {
        let html = slider(given);
        assert!(html.contains(&format!("value=\"{held}\"")), "{html}");
        assert!(
            html.contains(&format!("aria-valuetext=\"{held} MB\"")),
            "{html}"
        );
    }
}

#[test]
fn a_stepper_says_which_button_is_at_its_end() {
    let html = text(
        &Stepper::new(Label("Copies"), "copies")
            .min(1)
            .max(8)
            .value(8),
    );
    assert!(
        html.contains("aria-label=\"Decrease Copies\" aria-controls=\"copies\" class"),
        "{html}"
    );
    assert!(
        html.contains(
            "aria-label=\"Increase Copies\" aria-controls=\"copies\" aria-disabled=\"true\""
        ),
        "{html}"
    );
    assert!(
        html.contains("type=\"number\" inputmode=\"numeric\" min=\"1\" max=\"8\""),
        "{html}"
    );
}
