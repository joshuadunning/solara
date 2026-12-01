//! Templates: reusable project rules.

use gpui::{AnyElement, div, prelude::*};

use crate::theme::Theme;
use crate::ui;

pub fn render(theme: &Theme) -> AnyElement {
    let rules = [
        ("Audience", "Who the video is for"),
        (
            "What makes a good cut",
            "Guidance the AI follows when building storylines",
        ),
        ("Hook", "Target hook length and how to open the video"),
        (
            "Calls to action",
            "Midroll ad slot and other CTA placements",
        ),
        ("Intro and overlays", "Which intro and motion styles to use"),
        ("Outputs", "Long-form, Shorts and audio-only exports"),
    ];

    ui::page("templates")
        .child(ui::page_header(
            theme,
            "Templates",
            "Rules a project follows: audience, hook, midroll slot, intro, overlay styles and outputs.",
        ))
        .child(
            div()
                .flex()
                .flex_1()
                .gap_4()
                .child(
                    ui::panel(theme, "Templates")
                        .w_64()
                        .child(ui::placeholder(theme, "Template list")),
                )
                .child(
                    ui::panel(theme, "Rules")
                        .flex_1()
                        .children(rules.map(|(title, detail)| ui::list_row(theme, title, detail))),
                ),
        )
        .into_any_element()
}
