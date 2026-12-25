//! The states of `log_view` in the gallery, by name.

use chadcn::{Id, Label};
use chadcn_components::log_view::{Level, LogLine, LogView};
use maud::{Markup, Render};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("default", levels), ("empty", empty), ("long", long)];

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
