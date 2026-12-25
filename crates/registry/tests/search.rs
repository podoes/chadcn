//! Needs as someone would say them, and the component that has to come first.

use chadcn_registry::{describe_all, search::search};

const NEEDS: [(&str, &str); 100] = [
    ("pick one option", "choice"),
    ("single choice from a few", "choice"),
    ("choose a plan where each needs explaining", "choice"),
    ("pick a region from a long dropdown", "combobox"),
    ("a native select dropdown", "field"),
    ("yes or no in a form", "choice"),
    ("turn a setting on or off", "choice"),
    ("accept the terms", "choice"),
    ("confirm deletion", "confirm_dialog"),
    ("are you sure before destroying", "confirm_dialog"),
    ("modal form", "dialog"),
    ("secret input", "field"),
    ("password", "field"),
    ("email address", "field"),
    ("write a long multiline description", "field"),
    ("empty list", "empty_state"),
    ("nothing to show yet", "empty_state"),
    ("status of a deploy", "badge"),
    ("mark something as failed", "badge"),
    ("transient message", "toast"),
    ("tell the user it saved", "toast"),
    ("more actions", "menu"),
    ("several actions for one object", "menu"),
    ("compare rows of data", "table"),
    ("switch between sections of a page", "tabs"),
    ("navigation between sections", "tabs"),
    ("explain an icon button on hover", "tooltip"),
    ("group related content under a heading", "card"),
    ("a link that looks like a button", "button"),
    ("start a deploy when pressed", "button"),
    ("trash icon", "icon"),
    ("warn before leaving", "save_bar"),
    ("show a success notice", "notice"),
    ("progress indicator while deploying", "steps"),
    ("search box", "search_field"),
    ("filter the list by typing", "search_field"),
    ("drag to set a memory limit", "slider"),
    ("pick an amount in a range", "slider"),
    ("number of copies with plus and minus", "stepper"),
    ("increase or decrease a count", "stepper"),
    ("upload a file", "file_drop"),
    ("drag and drop a compose file", "file_drop"),
    ("segmented control", "choice"),
    ("toggle between a list view and a canvas view", "choice"),
    ("pick a date", "date_picker"),
    ("choose the day of a backup to restore", "date_picker"),
    ("warning banner at the top of a page", "notice"),
    ("message that stays on the page", "notice"),
    ("one big number with a label", "stat"),
    ("how many deploys happened today", "stat"),
    ("properties of an object as label and value", "key_value"),
    ("image port and restart policy of an app", "key_value"),
    ("show usage against a limit", "meter"),
    ("how much memory is used", "meter"),
    ("disk is nearly full", "meter"),
    ("copy an install command", "code_block"),
    ("show a config file", "code_block"),
    ("live logs of a running app", "log_view"),
    ("tail the build output", "log_view"),
    ("how far a deploy has come", "steps"),
    ("progress through named stages", "steps"),
    ("collapse advanced settings", "disclosure"),
    ("accordion that expands a section", "disclosure"),
    ("initials of the signed in account", "avatar"),
    ("round picture of a team member", "avatar"),
    ("label the region and architecture", "tag"),
    ("outlined chip for a role", "tag"),
    ("keyboard shortcut hint", "kbd"),
    ("which keys to press", "kbd"),
    ("uptime history over 90 days", "uptime_bar"),
    ("which days had an outage", "uptime_bar"),
    ("requests over time as a line graph", "chart"),
    ("plot traffic volume per minute", "chart"),
    ("page layout with a sidebar", "app_shell"),
    ("drawer navigation on a phone", "app_shell"),
    ("main navigation links of the app", "sidebar"),
    ("folders that open and close in the navigation", "sidebar"),
    ("header bar with search and notifications", "top_bar"),
    ("account button at the top of every page", "top_bar"),
    ("show where this page sits", "breadcrumb"),
    ("way back up to the parent page", "breadcrumb"),
    ("title of a page with its actions", "page_head"),
    ("page heading with tabs", "page_head"),
    ("page numbers under a long list", "pagination"),
    ("next and previous page", "pagination"),
    ("ctrl k window", "command_menu"),
    ("jump anywhere with the keyboard", "command_menu"),
    ("command palette", "command_menu"),
    ("unsaved changes bar", "save_bar"),
    ("save or discard a settings form", "save_bar"),
    ("type the name to delete", "confirm_dialog"),
    ("danger zone delete server", "confirm_dialog"),
    ("copy a connection string", "field"),
    ("reveal an api key", "field"),
    ("show a stored secret", "field"),
    ("searchable select", "combobox"),
    ("autocomplete a long list", "combobox"),
    ("typeahead to choose a repository", "combobox"),
    ("dropdown with a search box", "combobox"),
    ("help text with a link under a field", "field"),
];

#[test]
fn each_need_finds_its_component_first() {
    let all = describe_all().unwrap();
    let wrong: Vec<String> = NEEDS
        .iter()
        .filter_map(|(need, expected)| {
            let found: Vec<&str> = search(need, &all).iter().take(3).map(|d| d.name).collect();
            (found.first() != Some(expected))
                .then(|| format!("{need:?}: want {expected}, got {found:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_need_with_nothing_in_common_finds_nothing() {
    let all = describe_all().unwrap();
    assert!(search("kubernetes", &all).is_empty());
}
