//! Intro creator: episode cold opens (linked) and channel intros (standalone).

use gpui::{AnyElement, div, prelude::*, px};

use crate::route::Linking;
use crate::theme::Theme;
use crate::ui;

pub fn render(theme: &Theme, linking: Linking) -> AnyElement {
    let (side_title, side_body, timeline_body) = match linking {
        Linking::Project => (
            "Suggested quotes",
            "Ranked guest lines from the transcript; include, remove and reorder",
            "Quote montage over a building music bed; cuts snap to music hits, ending on a title card",
        ),
        Linking::Standalone => (
            "Intro styles",
            "Logo sting or title sequence styles from the library",
            "Reusable channel intro sequence",
        ),
    };

    div()
        .flex()
        .size_full()
        .gap_3()
        .p_3()
        .child(
            ui::panel(theme, side_title)
                .w(px(300.0))
                .child(ui::placeholder(theme, side_body)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_3()
                .child(
                    ui::panel(theme, "Preview")
                        .flex_1()
                        .child(ui::placeholder(theme, "Intro preview")),
                )
                .child(
                    ui::panel(theme, "Sequence")
                        .h(px(160.0))
                        .child(ui::placeholder(theme, timeline_body)),
                ),
        )
        .child(
            ui::panel(theme, "Music and title")
                .w(px(260.0))
                .child(ui::placeholder(
                    theme,
                    "Music bed, title card text, brand kit",
                ))
                .child(div().p_2().child(ui::button(
                    theme,
                    "save-intro",
                    "Save to library",
                    false,
                ))),
        )
        .into_any_element()
}
