//! What each component renders: the accessibility contract, escaping and forwarding.

use chadcn::{Attributes, Id, Label};
use chadcn_components::app_shell::AppShell;
use chadcn_components::avatar::Avatar;
use chadcn_components::badge::{Badge, Tone};
use chadcn_components::breadcrumb::Breadcrumb;
use chadcn_components::button::{Button, IconButton, Variant};
use chadcn_components::card::Card;
use chadcn_components::chart::{AreaChart, BarChart};
use chadcn_components::checkbox_group::CheckboxGroup;
use chadcn_components::choice::{Checkbox, RadioCard, RadioCards, Segmented, Switch};
use chadcn_components::code_block::CodeBlock;
use chadcn_components::combobox::Combobox;
use chadcn_components::command_menu::{CommandItem, CommandMenu, CommandResults};
use chadcn_components::confirm_dialog::ConfirmDialog;
use chadcn_components::data_table::{DataColumn, DataTable, Order};
use chadcn_components::date_picker::DayPicker;
use chadcn_components::date_range::DateRange;
use chadcn_components::dialog::Dialog;
use chadcn_components::disclosure::Disclosure;
use chadcn_components::drawer::Drawer;
use chadcn_components::empty_state::EmptyState;
use chadcn_components::field::{CopyField, SecretField};
use chadcn_components::field::{Input, InputKind, PasswordField, SelectField, TextArea};
use chadcn_components::file_drop::FileDrop;
use chadcn_components::kbd::Kbd;
use chadcn_components::key_value::{KeyValue, Layout};
use chadcn_components::list_item::{List, ListItem};
use chadcn_components::log_view::{Level, LogLine, LogView};
use chadcn_components::menu::{Item, Menu};
use chadcn_components::meter::{Meter, ShareMeter};
use chadcn_components::multi_select::MultiSelect;
use chadcn_components::notice::{Notice, Tone as NoticeTone};
use chadcn_components::one_time_code::OneTimeCode;
use chadcn_components::page_head::PageHead;
use chadcn_components::pagination::Pagination;
use chadcn_components::permission_grid::PermissionGrid;
use chadcn_components::popover::Popover;
use chadcn_components::save_bar::SaveBar;
use chadcn_components::search_field::SearchField;
use chadcn_components::sidebar::{NavFolder, NavGroup, NavItem, Sidebar};
use chadcn_components::slider::Slider;
use chadcn_components::stat::Stat;
use chadcn_components::stepper::Stepper;
use chadcn_components::steps::Steps;
use chadcn_components::table::{Column, Table};
use chadcn_components::tabs::{LinkTabs, TabPanels};
use chadcn_components::tag::Tag;
use chadcn_components::toast::{Toast, ToastRegion, Tone as ToastTone};
use chadcn_components::tooltip::Tooltip;
use chadcn_components::top_bar::TopBar;
use chadcn_components::uptime_bar::{Day, UptimeBar};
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
fn a_select_groups_options_and_greys_out_the_ones_that_cannot_be_picked() {
    let select = SelectField::new(Label("Server"), "server")
        .option("auto", "Auto")
        .group("Yours")
        .option("1", "one")
        .disabled_option("2", "two (offline)")
        .group("Lent")
        .option("3", "three")
        .render()
        .into_string();
    let want = "<option value=\"auto\">Auto</option>\
         <optgroup label=\"Yours\"><option value=\"1\">one</option>\
         <option value=\"2\" disabled>two (offline)</option></optgroup>\
         <optgroup label=\"Lent\"><option value=\"3\">three</option></optgroup></select>";
    assert!(select.contains(want), "{select}");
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
fn a_radio_card_holds_a_tag_and_lines_and_can_be_unavailable_alone() {
    let html = text(
        &RadioCards::new(Label("Recipe"), "recipe")
            .item(
                RadioCard::new("q4", "Q4", "Small.")
                    .tag(html! { "Fits" })
                    .details(html! { span { "Checked." } })
                    .autofocus(true),
            )
            .item(RadioCard::new("f16", "F16", "Too large.").disabled(true))
            .stacked()
            .hide_label(),
    );
    assert!(html.contains("<legend class=\"cn-sr\">Recipe"), "{html}");
    assert!(html.contains("cn-cards cn-cards-stacked"), "{html}");
    assert!(html.contains("value=\"q4\" autofocus"), "{html}");
    assert!(html.contains("value=\"f16\" disabled"), "{html}");
    assert!(!html.contains("<fieldset disabled"), "{html}");
    assert!(html.contains(">Q4 Fits</span>"), "{html}");
    assert!(html.contains("<span>Checked.</span>"), "{html}");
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
fn a_menu_trigger_takes_a_weight_and_can_be_off_and_an_item_ends_in_a_mark() {
    let menu = |menu: Menu<'_>| text(&menu);
    let new = Menu::new(Id::new("m"), Label("New"));
    let primary = menu(new.clone().primary());
    assert!(primary.contains("cn-button cn-button-primary"), "{primary}");
    assert!(!primary.contains("disabled"), "{primary}");
    let off = menu(new.clone().ghost().disabled(true));
    assert!(off.contains("cn-button cn-button-ghost"), "{off}");
    assert!(off.contains(" disabled class="), "{off}");
    let item = menu(new.item(Item::link("Stack", "/s").trailing(html! { "Beta" })));
    assert!(
        item.contains("Stack<span class=\"cn-menu-after\">Beta</span></a>"),
        "{item}"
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

#[test]
fn a_notice_says_its_tone_in_words_and_only_danger_interrupts() {
    let danger = text(&Notice::new("Pull failed.").tone(NoticeTone::Danger));
    assert!(danger.contains("role=\"alert\""), "{danger}");
    assert!(
        danger.contains("<span class=\"cn-sr\">Error: </span>Pull failed."),
        "{danger}"
    );
    let warning = text(&Notice::new("Soon.").tone(NoticeTone::Warning));
    assert!(warning.contains("role=\"status\""), "{warning}");
    assert!(warning.contains("Warning: </span>"), "{warning}");
}

#[test]
fn a_meter_stays_inside_its_bar_and_says_its_level() {
    let memory = |value| {
        text(
            &Meter::new(Label("Memory"), value)
                .limit(512.0, "MB")
                .warning_at(400.0),
        )
    };
    assert!(memory(256.0).contains("value=\"50\" aria-valuetext=\"256 of 512 MB\""));
    assert!(memory(400.0).contains("aria-valuetext=\"400 of 512 MB, Warning\""));
    let over = memory(600.0);
    assert!(
        over.contains("value=\"100\" aria-valuetext=\"600 of 512 MB, Over limit\""),
        "{over}"
    );
    for bad in [-5.0, f64::NAN, f64::INFINITY] {
        let html = text(&Meter::new(Label("Disk"), bad).ring());
        assert!(html.contains("value=\"0\""), "{html}");
    }
    let no_room = text(&Meter::new(Label("Quota"), 3.0).limit(0.0, ""));
    assert!(no_room.contains("value=\"0\""), "{no_room}");
}

#[test]
fn a_share_meter_lists_the_largest_parts_and_adds_up_the_rest() {
    let meter = [
        ("a", 1.0),
        ("b", 60.0),
        ("c", 2.0),
        ("d", 30.0),
        ("e", 3.0),
        ("f", 4.0),
    ]
    .into_iter()
    .fold(
        ShareMeter::new(Label("Disk")).total(200.0).unit("GB"),
        |m, (n, a)| m.part(n, a),
    );
    let html = text(&meter);
    let names: Vec<&str> = html
        .split("<span class=\"cn-share-name\">")
        .skip(1)
        .filter_map(|s| s.split('<').next())
        .collect();
    assert_eq!(names, ["b", "d", "f", "e", "everything else", "free"]);
    assert!(html.contains("3 GB</span>"), "{html}");
    assert!(html.contains("100 GB</span>"), "{html}");
}

#[test]
fn a_log_view_holds_only_lines_and_a_line_renders_alone() {
    let line = LogLine::new("up")
        .time("1:00")
        .source("api")
        .level(Level::Warn);
    let alone = text(&line);
    assert_eq!(
        alone,
        "<div class=\"cn-log-line cn-log-warn\"><span class=\"cn-log-time\">1:00</span> \
         <span class=\"cn-log-level\">warn</span> <span class=\"cn-log-source\">api</span> \
         <span class=\"cn-log-message\">up</span></div>"
    );
    let view = text(&LogView::new(Id::new("l"), Label("Log")).line(line));
    assert!(
        view.ends_with(&format!("class=\"cn-log\">{alone}</div>")),
        "{view}"
    );
    let empty = text(&LogView::new(Id::new("e"), Label("Log")));
    assert!(empty.ends_with("class=\"cn-log\"></div>"), "{empty}");
}

#[test]
fn log_tools_stay_out_of_a_form_and_escape_the_title() {
    let html = text(
        &LogView::new(Id::new("l"), Label("Log"))
            .title("<b>x</b>")
            .tools(),
    );
    assert!(html.contains("&lt;b&gt;x&lt;/b&gt;</h2>"), "{html}");
    assert_eq!(html.matches("<input").count(), 6, "{html}");
    assert_eq!(html.matches("form=\"\"").count(), 6, "{html}");
}

#[test]
fn a_code_block_keeps_a_leading_newline_and_offers_copy_only_when_asked() {
    let plain = text(&CodeBlock::new(Label("Unit"), "\n  indented"));
    assert!(plain.contains("<code>\n  indented</code>"), "{plain}");
    assert!(!plain.contains("data-cn-copy"), "{plain}");
}

#[test]
fn steps_mark_the_running_one_and_say_every_state() {
    let steps = |now| {
        text(
            &Steps::new(Label("Deploy"))
                .step("Clone")
                .step("Build")
                .step("Start")
                .now(now),
        )
    };
    let html = steps(2);
    for part in [
        "Clone<span class=\"cn-sr\">, done",
        "Build<span class=\"cn-sr\">, running",
        "Start<span class=\"cn-sr\">, not started",
    ] {
        assert!(html.contains(part), "{part} missing in {html}");
    }
    assert_eq!(html.matches("aria-current=\"step\"").count(), 1, "{html}");
    let done = steps(9);
    assert_eq!(done.matches(", done").count(), 3, "{done}");
    assert!(!done.contains("aria-current"), "{done}");
}

#[test]
fn an_avatar_shows_two_characters_and_is_named() {
    let html = text(&Avatar::new(Label("Åsa Öberg"), "ÅÖX"));
    assert!(html.contains("aria-label=\"Åsa Öberg\""), "{html}");
    assert!(html.ends_with(">ÅÖ</button>"), "{html}");
}

#[test]
fn an_uptime_bar_counts_its_days_in_words() {
    let html =
        text(&UptimeBar::new(Label("api")).days([Day::Up, Day::Up, Day::Degraded, Day::NoData]));
    assert!(
        html.contains("aria-label=\"api. 4 days: 2 up, 1 degraded, 0 down, 1 without data.\""),
        "{html}"
    );
    let html = text(&UptimeBar::new(Label("api")).titled_day(Day::Down, "3 March: 12% <up>"));
    assert!(
        html.contains("<title>3 March: 12% &lt;up&gt;</title></rect>"),
        "{html}"
    );
}

#[test]
fn a_chart_holds_its_numbers_gaps_and_marks_as_text() {
    let html = text(
        &AreaChart::new(
            Label("Load"),
            [Some(2.5), None, Some(7.0), Some(-3.0), Some(f64::NAN)],
        )
        .unit("ms")
        .mark(2)
        .mark(99),
    );
    assert!(
        html.contains("Load. 5 points, lowest 0 ms, highest 7 ms, 2 without data."),
        "{html}"
    );
    for cell in [
        "<td>2.5 ms</td>",
        "<td>no data</td>",
        "<td>7 ms, marked</td>",
    ] {
        assert!(html.contains(cell), "{cell} missing in {html}");
    }
    assert_eq!(html.matches("cn-chart-mark").count(), 1, "{html}");
    assert!(!html.contains("NaN"), "{html}");
}

#[test]
fn a_chart_with_nothing_to_draw_says_so() {
    for html in [
        text(&AreaChart::new(Label("None"), [0.0; 0])),
        text(&BarChart::new(Label("Gaps"), [None::<f64>, None])),
    ] {
        assert!(html.contains(">No data</div>"), "{html}");
        assert!(!html.contains("<svg"), "{html}");
    }
}

#[test]
fn huge_and_tiny_values_draw_finite_shapes() {
    for values in [[f64::MAX, 0.0], [0.0, 0.0], [f64::MIN_POSITIVE, 1.0]] {
        let area = text(&AreaChart::new(Label("x"), values));
        let bars = text(&BarChart::new(Label("x"), values));
        for html in [area, bars] {
            assert!(!html.contains("NaN") && !html.contains("inf"), "{html}");
        }
    }
}

#[test]
fn user_text_is_escaped_in_display_components() {
    let all = [
        text(&Notice::new(EVIL).tone(NoticeTone::Danger)),
        text(&Stat::new(Label(EVIL), EVIL).note(EVIL)),
        text(&KeyValue::new().row(EVIL, html! {})),
        text(&Meter::new(Label(EVIL), 1.0).limit(2.0, EVIL)),
        text(&Meter::new(Label(EVIL), 1.0).ring()),
        text(&ShareMeter::new(Label(EVIL)).unit(EVIL).part(EVIL, 1.0)),
        text(&CodeBlock::new(Label(EVIL), EVIL).copy()),
        text(
            &LogView::new(Id::new(EVIL), Label(EVIL))
                .line(LogLine::new(EVIL).time(EVIL).source(EVIL)),
        ),
        text(&Steps::new(Label(EVIL)).step(EVIL)),
        text(&Disclosure::new(Label(EVIL), html! {})),
        text(&Avatar::new(Label(EVIL), EVIL)),
        text(&Tag::new(EVIL)),
        text(&Kbd::new(EVIL)),
        text(&UptimeBar::new(Label(EVIL)).day(Day::Up).range(EVIL, EVIL)),
        text(&AreaChart::new(Label(EVIL), [1.0]).unit(EVIL).x_label(EVIL)),
        text(&BarChart::new(Label(EVIL), [1.0]).unit(EVIL).x_label(EVIL)),
    ];
    for html in all {
        assert!(!html.contains("<script>"), "{html}");
    }
}

#[test]
fn a_closed_folder_keeps_the_current_and_marked_items_in_sight() {
    let apps = NavFolder::new(Id::new("apps"), "Apps")
        .attr("data-on:cn-fold", "save()")
        .item(NavItem::new("web", "/web"))
        .folder(
            NavFolder::new(Id::new("data"), "Data")
                .item(NavItem::new("db", "/db").current())
                .item(NavItem::new("cache", "/cache")),
        );
    let html = text(&Sidebar::new(Label("Main")).group(NavGroup::new().folder(apps)));
    assert!(
        html.contains("<details id=\"apps\" data-cn-open=\"false\" class=\"cn-nav-folder\" data-on:cn-fold=\"save()\">"),
        "{html}"
    );
    let (_, after) = html.rsplit_once("</details>").unwrap();
    assert!(
        after.contains("href=\"/db\" aria-current=\"page\""),
        "{after}"
    );
    assert!(
        !after.contains("/web") && !after.contains("/cache"),
        "{after}"
    );
    assert!(html.contains("2 more"), "{html}");
}

#[test]
fn an_item_puts_its_actions_beside_the_link_and_escapes_its_text() {
    let html = text(
        &NavItem::new(EVIL, EVIL)
            .badge(Badge::new("3").render())
            .actions(html! { button { "Menu" } }),
    );
    assert!(!html.contains("<script>"), "{html}");
    let (link, rest) = html.split_once("</a>").unwrap();
    assert!(
        link.contains("cn-badge") && !link.contains("<button"),
        "{html}"
    );
    assert!(rest.contains("<button>Menu</button>"), "{html}");
}

#[test]
fn the_shell_ties_its_menu_buttons_to_the_drawer_and_has_a_way_past_it() {
    let html = text(
        &AppShell::new(Id::new("shell"), html! { "links" })
            .top(TopBar::new().end(html! { "me" }).render())
            .content(PageHead::new(EVIL).render()),
    );
    assert!(html.contains("href=\"#shell-content\""), "{html}");
    assert!(html.contains("<main id=\"shell-content\""), "{html}");
    assert!(
        html.contains("id=\"shell-drawer\" popover=\"auto\""),
        "{html}"
    );
    assert_eq!(html.matches("popovertarget=\"shell-drawer\"").count(), 2);
    assert!(!html.contains("<script>"), "{html}");
}

#[test]
fn a_page_head_keeps_its_status_beside_the_title_and_out_of_it() {
    let html = text(
        &PageHead::new("edge-1")
            .mark(html! { i {} })
            .beside(html! { b { "Online" } }),
    );
    assert!(
        html.contains("<div class=\"cn-page-mark\"><i></i></div>"),
        "{html}"
    );
    assert!(html.contains(">edge-1</h1><b>Online</b></div>"), "{html}");
    let bare = text(&PageHead::new("edge-1"));
    assert!(
        !bare.contains("cn-page-mark") && !bare.contains("cn-page-line"),
        "{bare}"
    );
}

#[test]
fn a_fact_without_a_value_leaves_no_row() {
    let html = text(
        &KeyValue::new()
            .layout(Layout::Above)
            .maybe_row("Port", Some(html! { "8080" }))
            .maybe_row("Digest", None),
    );
    assert!(html.contains("cn-kv-above"), "{html}");
    assert_eq!(html.matches("<dt").count(), 1, "{html}");
    assert!(!html.contains("Digest"), "{html}");
}

#[test]
fn a_breadcrumb_ends_at_the_current_page_and_marks_the_parent() {
    let html = text(
        &Breadcrumb::new(Label("Breadcrumb"), "api")
            .parent("Projects", "/p")
            .parent(EVIL, "/p/x"),
    );
    assert!(html.contains("aria-current=\"page\">api</span>"), "{html}");
    assert!(html.contains("cn-crumb-far\"><a href=\"/p\""), "{html}");
    assert!(
        html.contains("cn-crumb-parent\"><a href=\"/p/x\""),
        "{html}"
    );
    assert!(!html.contains("<script>"), "{html}");
}

#[test]
fn pagination_links_the_ends_and_neighbours_and_clamps_the_page() {
    let pages = |count, current| {
        let html = text(&Pagination::new(Label("Pages"), count, "?p={page}").current(current));
        let shown: Vec<String> = html
            .split("<li")
            .skip(1)
            .filter(|li| !li.contains("aria-label"))
            .map(|li| {
                let inner = li.split_once('>').unwrap().1.split("</li>").next().unwrap();
                inner
                    .replace("</a>", "")
                    .rsplit('>')
                    .next()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        (shown.join(" "), html)
    };
    assert_eq!(pages(11, 6).0, "1 … 5 6 7 … 11");
    assert_eq!(pages(11, 4).0, "1 2 3 4 5 … 11");
    assert_eq!(pages(0, 7).0, "1");
    assert_eq!(
        pages(u32::MAX, u32::MAX).0,
        format!("1 … {} {}", u32::MAX - 1, u32::MAX)
    );
    let (_, first) = pages(3, 1);
    assert!(
        first.contains("<a role=\"link\" aria-disabled=\"true\" aria-label=\"Previous page\""),
        "{first}"
    );
    assert!(first.contains("href=\"?p=2\" rel=\"next\""), "{first}");
}

#[test]
#[should_panic(expected = "put {page} in the href")]
fn pagination_refuses_an_href_without_a_page() {
    let _ = Pagination::new(Label("Pages"), 3, "/deploys");
}

#[test]
fn the_command_window_is_a_combobox_over_the_results_it_is_given() {
    let id = Id::new("search");
    let results = CommandResults::new(id)
        .group("Apps")
        .item(CommandItem::link(EVIL, "/a").detail(EVIL))
        .group("Actions")
        .item(CommandItem::button("Deploy"));
    let html = text(
        &CommandMenu::new(id, Label("Search"))
            .results(results)
            .attr("data-bind:q", ""),
    );
    assert!(html.contains("commandfor=\"search\""), "{html}");
    assert!(html.contains("aria-controls=\"search-list\""), "{html}");
    assert!(html.contains("data-bind:q=\"\""), "{html}");
    assert!(
        html.contains("id=\"search-option-1\" role=\"option\""),
        "{html}"
    );
    assert!(html.contains("2 results"), "{html}");
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert!(!html.contains("<script>"), "{html}");
    let none = text(&CommandResults::new(id).empty(EVIL));
    assert!(
        none.contains("cn-empty") && none.contains("0 results"),
        "{none}"
    );
    assert!(!none.contains("<script>"), "{none}");
}

#[test]
#[should_panic(expected = "CommandResults::new of the same id")]
fn the_command_window_refuses_results_made_for_another() {
    let _ =
        CommandMenu::new(Id::new("a"), Label("Search")).results(CommandResults::new(Id::new("b")));
}

#[test]
fn help_takes_a_link_and_escapes_text() {
    let linked = Input::new(Label("Registry"), "registry")
        .help(html! { "See " a href="/registries" { "registries" } "." })
        .render()
        .into_string();
    assert!(
        linked.contains(
            "<p id=\"registry-help\" class=\"cn-help\">See <a href=\"/registries\">registries</a>.</p>"
        ),
        "{linked}"
    );
    let text = Input::new(Label("A"), "a")
        .help("<b>")
        .render()
        .into_string();
    assert!(text.contains("&lt;b&gt;"), "{text}");
}

#[test]
fn the_new_patterns_escape_what_they_are_given() {
    let nasty = "\"><script>x</script>";
    let rendered = [
        CopyField::new(Label(nasty), "c", "</textarea><script>x</script>").render(),
        SecretField::new(Label(nasty), "s", nasty).render(),
        Combobox::new(Label(nasty), "b")
            .placeholder(nasty)
            .group(nasty)
            .detailed(nasty, nasty, nasty)
            .render(),
        ConfirmDialog::new(Id::new("d"), nasty, nasty, Label(nasty))
            .name(nasty)
            .type_to_confirm()
            .error(nasty)
            .render(),
        SaveBar::new(&["a"]).error(nasty).render(),
        MultiSelect::new(Label(nasty), "m")
            .placeholder(nasty)
            .group(nasty)
            .detailed(nasty, nasty, nasty)
            .error(nasty)
            .render(),
        DateRange::new(Label(nasty), "from", "to")
            .value(nasty, nasty)
            .preset(nasty, nasty, nasty)
            .placeholder(nasty)
            .render(),
        OneTimeCode::new(Label(nasty), "o").value(nasty).render(),
        Popover::new(Id::new("p"), Label(nasty)).render(),
        Drawer::new(Id::new("w"), nasty).description(nasty).render(),
        DataTable::new(Id::new("t"), Label(nasty))
            .sort_href("\"><script>{sort}")
            .column(DataColumn::new(nasty).sort(nasty))
            .bulk(nasty, html! { "Delete" })
            .row(nasty, Label(nasty), [html! { (nasty) }])
            .render(),
    ];
    for html in rendered.map(maud::Markup::into_string) {
        assert!(!html.contains("<script>"), "{html}");
    }
}

#[test]
#[should_panic(expected = "signal names")]
fn a_save_bar_field_cannot_carry_script() {
    let _ = SaveBar::new(&["a); alert(1"]);
}

#[test]
fn a_badge_says_waiting_and_unreachable_with_their_own_marks() {
    let html = |tone| Badge::new("x").tone(tone).busy().render().into_string();
    assert!(html(Tone::Waiting).contains("cn-badge-waiting cn-badge-busy"));
    assert!(html(Tone::Unreachable).contains("cn-badge-unreachable"));
}

#[test]
fn a_stacked_table_labels_its_cells_and_names_each_row() {
    let html = Table::new(Label("Keys"))
        .id("keys")
        .row_headers()
        .stacked()
        .column("Name")
        .column("Used")
        .column("")
        .row([html! { "ci" }, html! { "today" }, html! { "x" }])
        .render()
        .into_string();
    assert!(html.contains(r#"id="keys""#), "{html}");
    assert!(html.contains(r#"<th scope="row">ci</th>"#), "{html}");
    assert!(
        html.contains(r#"<td data-label="Used">today</td>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<td class="cn-table-act">x</td>"#),
        "{html}"
    );
}

#[test]
fn a_menu_takes_the_trigger_and_items_the_app_draws() {
    let html = Menu::new(Id::new("who"), Label("Account"))
        .trigger("me", html! { b { "AL" } })
        .content(html! { a class="cn-menu-item" href="/out" { "Out" } })
        .render()
        .into_string();
    assert!(
        html.contains(r#"popovertarget="who" aria-haspopup="menu" aria-expanded="false" aria-label="Account" class="me"><b>AL</b></button>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<a class="cn-menu-item" href="/out">Out</a></div>"#),
        "{html}"
    );
}

#[test]
fn a_save_bar_can_show_what_the_server_says_through_signals() {
    let html = SaveBar::new(&["a"])
        .save_label("Save limits")
        .busy_signal("_busy")
        .error_signal("_error")
        .render()
        .into_string();
    assert!(html.contains(r#"data-show="$_error""#), "{html}");
    assert!(html.contains(r#"data-text="$_error""#), "{html}");
    assert!(
        html.contains(r#"data-indicator="_busy" data-attr:disabled="$_busy""#),
        "{html}"
    );
    assert!(
        html.contains("; $_error = &#39;&#39;") || html.contains("; $_error = ''"),
        "{html}"
    );
    assert!(html.contains("<span>Save limits</span>"), "{html}");
}

#[test]
fn an_avatar_picture_lies_over_the_initials_and_a_meter_speaks_the_apps_words() {
    let avatar = Avatar::new(Label("Ada"), "A")
        .still()
        .picture("/a.png")
        .render()
        .into_string();
    assert!(avatar.contains(r#">A<img src="/a.png" alt="""#), "{avatar}");

    let meter = Meter::new(Label("Memory"), 100.0)
        .danger_at(100.0)
        .text("4 GB of 4 GB")
        .words("Almost at the limit", "Limit reached")
        .render()
        .into_string();
    assert!(meter.contains("4 GB of 4 GB, Limit reached"), "{meter}");
}

#[test]
fn steps_and_toasts_can_follow_the_page() {
    let steps = Steps::new(Label("Setup"))
        .step("One")
        .now_signal("step")
        .render()
        .into_string();
    assert!(
        steps.contains("data-attr:aria-current=\"$step == 1 ?"),
        "{steps}"
    );
    let region = ToastRegion::new().id("toasts").render().into_string();
    assert!(region.contains(r#"id="toasts""#), "{region}");
}

#[test]
fn a_command_result_shows_what_matched_and_takes_the_apps_mark() {
    let menu = Id::new("search");
    let html = CommandResults::new(menu)
        .highlight("PI")
        .item(CommandItem::link("<api>", "/a").mark(html! { i {} }))
        .render()
        .into_string();
    assert!(html.contains("<i></i>"), "{html}");
    assert!(html.contains("&lt;a<b>pi</b>&gt;"), "{html}");
}

#[test]
fn a_button_keeps_trailing_markup_after_its_label() {
    let html = Button::new("Manage")
        .trailing(html! { span { " keys" } })
        .render()
        .into_string();
    assert!(
        html.ends_with("<span>Manage</span><span> keys</span></button>"),
        "{html}"
    );
}

#[test]
fn a_shell_keeps_the_apps_ids_and_its_own_drawings_in_the_sidebar() {
    let mut row = chadcn::Attrs::default();
    row.set("data-drop", "f1");
    let nav = Sidebar::new(Label("Main"))
        .lead(html! { p { "lead" } })
        .group(
            NavGroup::new().folder(
                NavFolder::new(Id::new("f"), "Apps")
                    .actions(html! { button {} })
                    .row(row)
                    .item(NavItem::new("web", "/web").mark(html! { i {} })),
            ),
        );
    let html = AppShell::new(Id::new("s"), nav.render())
        .ids("side", "main")
        .menu_at_end()
        .top(html! { "TOP" })
        .below(html! { footer {} })
        .render()
        .into_string();
    assert!(
        html.contains(r##"href="#main""##) && html.contains(r#"id="side" popover="auto""#),
        "{html}"
    );
    assert!(
        html.find("TOP") < html.find(r#"aria-label="Open menu""#),
        "{html}"
    );
    assert!(
        html.contains(r#"class="cn-nav-acted" data-drop="f1""#),
        "{html}"
    );
    assert!(
        html.contains("<i></i>") && html.ends_with("<footer></footer></div>"),
        "{html}"
    );
}

#[test]
fn a_folder_listed_once_never_draws_a_link_twice() {
    let folder = |open| {
        NavFolder::new(Id::new("f"), "Data")
            .listed_once()
            .open(open)
            .item(NavItem::new("db", "/db").stays())
            .item(NavItem::new("api", "/api"))
            .render()
            .into_string()
    };
    for html in [folder(false), folder(true)] {
        assert_eq!(html.matches("href=\"/db\"").count(), 1, "{html}");
        assert_eq!(html.matches("href=\"/api\"").count(), 1, "{html}");
    }
}

#[test]
fn a_data_table_links_each_column_to_its_next_order() {
    let table = |order| {
        text(
            &DataTable::new(Id::new("apps"), Label("Apps"))
                .sort_href("/apps?q=a&sort={sort}")
                .sorted("name", order)
                .column(DataColumn::new("Name").sort("name"))
                .column(DataColumn::new("Memory").sort("memory"))
                .column("Region")
                .row(
                    "1",
                    Label("api"),
                    [html! { "api" }, html! { "1" }, html! { "fsn" }],
                ),
        )
    };
    let up = table(Order::Ascending);
    assert!(
        up.contains(
            "aria-sort=\"ascending\"><a class=\"cn-data-sort\" href=\"/apps?q=a&amp;sort=-name\""
        ),
        "{up}"
    );
    assert!(up.contains("href=\"/apps?q=a&amp;sort=memory\""), "{up}");
    assert!(up.contains("<th scope=\"col\">Region</th>"), "{up}");
    assert!(!up.contains("type=\"checkbox\""), "{up}");
    let down = table(Order::Descending);
    assert!(
        down.contains(
            "aria-sort=\"descending\"><a class=\"cn-data-sort\" href=\"/apps?q=a&amp;sort=name\""
        ),
        "{down}"
    );
}

#[test]
fn a_date_range_says_the_year_once_unless_it_changes() {
    let says = |from, to| text(&DateRange::new(Label("Period"), "from", "to").value(from, to));
    for (from, to, expected) in [
        ("2026-03-09", "2026-03-15", ">9 Mar – 15 Mar 2026<"),
        ("2025-12-30", "2026-01-02", ">30 Dec 2025 – 2 Jan 2026<"),
        ("2026-03-09", "2026-03-09", ">9 Mar 2026<"),
        ("2026-03-09", "", ">From 9 Mar 2026<"),
        ("", "2026-03-15", ">Until 15 Mar 2026<"),
        ("", "", ">Choose dates<"),
        ("2026-13-09", "nonsense", ">Choose dates<"),
    ] {
        let html = says(from, to);
        assert!(html.contains(expected), "{expected}: {html}");
    }
}

#[test]
fn a_stacked_data_table_labels_its_cells() {
    let table = || {
        DataTable::new(Id::new("apps"), Label("Apps"))
            .column("Name")
            .column("Region")
            .row("1", Label("api"), [html! { "api" }, html! { "fsn" }])
    };
    let html = text(&table().stacked());
    assert!(
        html.contains("<td data-label=\"Region\">fsn</td>"),
        "{html}"
    );
    assert!(!text(&table()).contains("data-label"));
}

#[test]
fn a_list_item_links_its_title_and_leaves_out_what_it_lacks() {
    let html = text(&List::new(Label("Apps")).item(ListItem::new("<api>").href("/a?b&c")));
    assert!(
        html.contains("<a href=\"/a?b&amp;c\" class=\"cn-list-title\">&lt;api&gt;</a>"),
        "{html}"
    );
    for part in [
        "cn-list-icon",
        "cn-list-detail",
        "cn-list-status",
        "cn-list-actions",
    ] {
        assert!(!html.contains(part), "{part} in {html}");
    }
}

#[test]
fn a_tick_for_all_needs_more_than_one_to_tick() {
    let one =
        || CheckboxGroup::new(Label("Send to"), "to").option(Checkbox::new(Label("ops"), "a"));
    assert!(!text(&one()).contains("data-cn-all"));
    let two = text(&one().option(Checkbox::new(Label("dev"), "b")));
    assert_eq!(two.matches("data-cn-all").count(), 1, "{two}");
    assert!(two.contains("aria-label=\"Select all: Send to\""), "{two}");
}

#[test]
fn a_permission_grid_names_every_tick_and_marks_what_does_not_exist() {
    let html = text(
        &PermissionGrid::new(Label("Permissions"))
            .action("View")
            .action("Delete")
            .row(
                "Audit log",
                [
                    Some(Checkbox::new(Label("View the audit log"), "read_audit")),
                    None,
                ],
            ),
    );
    assert!(
        html.contains("<label for=\"read_audit\" class=\"cn-label\">View the audit log</label>"),
        "{html}"
    );
    assert_eq!(html.matches("cn-perm-none").count(), 1, "{html}");
    assert!(
        html.contains("<caption class=\"cn-sr\">Permissions</caption>"),
        "{html}"
    );
}
