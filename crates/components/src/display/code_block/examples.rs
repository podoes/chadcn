//! The states of `code_block` in the gallery, by name.

use chadcn::Label;
use chadcn_components::code_block::CodeBlock;
use maud::{Markup, Render};

use crate::states::{Example, column};

pub(crate) const STATES: &[Example] = &[("plain", plain), ("copy", copy), ("long", long)];

const UNIT: &str = "[Container]\nImage=ghcr.io/chikof/api:9f3c2ab\nPublishPort=8080:8080\nNetwork=chiko-web.network";

fn plain() -> Markup {
    column(&CodeBlock::new(Label("Quadlet unit"), UNIT).render())
}

fn copy() -> Markup {
    column(&CodeBlock::new(Label("Unit to copy"), UNIT).copy().render())
}

fn long() -> Markup {
    column(
        &CodeBlock::new(
            Label("Deploy token"),
            "pk_live_9f3c2ab0d1e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a09f3c2ab0d1e4f5a6b7c8d9e0f1a2b3",
        )
        .copy()
        .render(),
    )
}
