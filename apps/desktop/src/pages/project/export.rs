//! Export: render the long-form edit, Shorts and audio-only versions.

use gpui::{AnyElement, div, prelude::*, px};

use crate::theme::Theme;
use crate::ui;

pub fn render(theme: &Theme) -> AnyElement {
    let outputs = [
        ("Long-form edit", "16:9"),
        ("Shorts", "9:16"),
        ("Audio only", "Podcast feed"),
    ];
    let checks = [
        "Loudness",
        "Caption accuracy",
        "Hook length",
        "Gaps or black frames",
        "Brand-term spelling",
        "Music licensing",
    ];

    div()
        .flex()
        .size_full()
        .gap_3()
        .p_3()
        .child(
            ui::panel(theme, "Outputs")
                .flex_1()
                .children(outputs.map(|(title, detail)| ui::list_row(theme, title, detail)))
                .child(ui::placeholder(theme, "Render queue and progress")),
        )
        .child(
            ui::panel(theme, "Pre-flight checks")
                .w(px(340.0))
                .children(checks.map(|check| ui::list_row(theme, check, "Not run")))
                .child(div().flex_1())
                .child(
                    div()
                        .p_2()
                        .child(ui::button(theme, "render", "Render all", true)),
                ),
        )
        .into_any_element()
}
