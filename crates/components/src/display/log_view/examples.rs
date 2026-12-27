//! The states of `log_view` in the gallery, by name.

use chadcn::{Attributes, Id, Label};
use chadcn_components::log_view::{Level, LogLine, LogView};
use maud::{Markup, Render};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[
    ("default", levels),
    ("tools", tools),
    ("ended", ended),
    ("empty", empty),
    ("long", long),
];

fn levels() -> Markup {
    let line = |time, message| LogLine::new(message).time(time);
    column(
        &LogView::new(Id::new("log-levels"), Label("Live logs"))
            .line(line("14:06:01", "listening on 0.0.0.0:8080").source("api"))
            .line(line("14:06:04", "GET /healthz 200 in 1 ms").source("api"))
            .line(line("14:06:09", "pool is at 18 of 20 connections").source("postgres").level(Level::Warn))
            .line(line("14:06:12", "timeout talking to valkey after 5 s").source("api").level(Level::Error))
            .line(line("14:06:13", "valkey is back, retried 3 jobs").source("worker"))
            .line(LogLine::new("a line without a time, longer than the pane so that it has to wrap onto a second row on any screen, registry.internal.example.com/a-team-with-a-very-long-name/an-image:sha256-9f3c2ab0d1e4f5a6b7c8d9e0f1"))
            .render(),
    )
}

fn tools() -> Markup {
    let line = |time, message| LogLine::new(message).time(time);
    column(
        &LogView::new(Id::new("log-tools"), Label("Build log"))
            .title("Build log #148")
            .tools()
            .line(line("14:06:01", "Step 1 of 3: fetch the source").level(Level::Step))
            .line(line("14:06:02", "cache key 9f3c2ab0").level(Level::Debug))
            .line(line("14:06:04", "Compiling api v0.3.1"))
            .line(line("14:06:19", "unused variable: port").level(Level::Warn))
            .line(
                line("14:06:22", "could not reach the registry, trying again").level(Level::Error),
            )
            .line(line("14:06:31", "Successfully built api:148").level(Level::Success))
            .render(),
    )
}

fn ended() -> Markup {
    column(
        &LogView::new(Id::new("log-ended"), Label("Run log"))
            .tools()
            .flag("data-cn-ended")
            .line(LogLine::new("142 orders exported").time("02:00:07"))
            .render(),
    )
}

fn empty() -> Markup {
    column(&LogView::new(Id::new("log-empty"), Label("Build log")).render())
}

fn long() -> Markup {
    let messages: Vec<String> = (1..=200)
        .map(|n| format!("request {n} handled in 3 ms"))
        .collect();
    column(
        &LogView::new(Id::new("log-long"), Label("Request log"))
            .lines(messages.iter().map(|m| LogLine::new(m).source("web")))
            .render(),
    )
}
