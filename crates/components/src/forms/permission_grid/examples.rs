//! The states of `permission_grid` in the gallery, by name.

use chadcn::{Attributes, Label};
use chadcn_components::card::Card;
use chadcn_components::choice::Checkbox;
use chadcn_components::permission_grid::PermissionGrid;
use maud::{Markup, Render, html};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", default),
    ("read-only", read_only),
    ("long", long),
];

const ACTIONS: [&str; 4] = ["Create", "View", "Change", "Delete"];

/// Rows of ticks: `x` is on, `.` is off, `#` is off and cannot be changed, `-` does not exist.
fn grid(id: &str, rows: &[(&str, &str)], locked: bool) -> Markup {
    let names: Vec<Vec<(String, String)>> = rows
        .iter()
        .map(|(row, _)| {
            ACTIONS
                .iter()
                .map(|action| {
                    (
                        format!("{action} {row}"),
                        format!("{id}-{action}-{row}").replace(' ', "-"),
                    )
                })
                .collect()
        })
        .collect();
    let empty = ACTIONS.into_iter().fold(
        PermissionGrid::new(Label("Permissions")),
        PermissionGrid::action,
    );
    let full = rows
        .iter()
        .zip(&names)
        .fold(empty, |grid, ((row, ticks), names)| {
            grid.row(
                row,
                ticks.chars().zip(names).map(|(tick, (label, name))| {
                    (tick != '-').then(|| {
                        let box_ = Checkbox::new(Label(label), name)
                            .checked(tick == 'x')
                            .disabled(locked || tick == '#');
                        if tick == '#' {
                            box_.attr("title", "You don't hold this permission.")
                        } else {
                            box_
                        }
                    })
                }),
            )
        });
    column(&html! { (Card::new().title("Permissions").body(full.render())) })
}

const ROWS: &[(&str, &str)] = &[
    ("Projects", "xxx."),
    ("Servers", ".x.."),
    ("Team settings", "-x.-"),
    ("Members and invites", ".x##"),
    ("Databases", "xxx."),
];

fn default() -> Markup {
    grid("perm", ROWS, false)
}

fn read_only() -> Markup {
    grid("perm-off", ROWS, true)
}

fn long() -> Markup {
    grid(
        "perm-long",
        &[
            ("averyveryveryveryveryverylongresourcename", "x..."),
            ("Backup destinations and their stored credentials", ".x.."),
        ],
        false,
    )
}
