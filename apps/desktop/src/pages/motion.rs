//! Motion editor: 2D, 2.5D and 3D overlays in the workspace's saved styles.

use gpui::{AnyElement, div, prelude::*, px};

use crate::route::Linking;
use crate::theme::Theme;
use crate::ui;

const KINDS: [&str; 7] = [
    "Lower-third",
    "Stat callout",
    "Quote card",
    "Chapter title",
    "Sponsor bumper",
    "Subscribe nudge",
    "End screen",
];

pub fn render(theme: &Theme, linking: Linking) -> AnyElement {
    let suggestions = match linking {
        Linking::Project => ui::panel(theme, "Suggested overlays")
            .h(px(180.0))
            .child(ui::placeholder(
                theme,
                "Names, numbers, companies and key claims from the transcript, placed at the right moments; accept or skip each",
            )),
        Linking::Standalone => ui::panel(theme, "Describe a graphic")
            .h(px(140.0))
            .child(ui::placeholder(theme, "Prompt for a new graphic, saved as a style")),
    };

    div()
        .flex()
        .size_full()
        .gap_3()
        .p_3()
        .child(
            ui::panel(theme, "Graphic types")
                .w(px(240.0))
                .children(KINDS.map(|kind| ui::list_row(theme, kind, "")))
                .child(ui::placeholder(theme, "Saved styles")),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_3()
                .child(
                    ui::panel(theme, "Canvas")
                        .flex_1()
                        .child(ui::placeholder(theme, "Overlay preview")),
                )
                .child(suggestions),
        )
        .child(
            ui::panel(theme, "Properties")
                .w(px(260.0))
                .child(ui::placeholder(
                    theme,
                    "Text, timing, depth (2D / 2.5D / 3D), style",
                ))
                .child(
                    div()
                        .p_2()
                        .child(ui::button(theme, "save-style", "Save as style", false)),
                ),
        )
        .into_any_element()
}
