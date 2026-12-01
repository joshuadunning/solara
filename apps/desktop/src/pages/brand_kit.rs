//! Brand kit: colors, fonts and logos applied by every tool.

use gpui::{AnyElement, prelude::*};

use crate::theme::Theme;
use crate::ui;

pub fn render(theme: &Theme) -> AnyElement {
    ui::page("brand-kit")
        .child(ui::page_header(
            theme,
            "Brand kit",
            "Colors, fonts and logos. Intros, motion graphics and thumbnails re-render when these change.",
        ))
        .child(ui::grid(
            3,
            ["Colors", "Fonts", "Logos"].map(|section| {
                ui::panel(theme, section)
                    .h_48()
                    .child(ui::placeholder(theme, format!("{section} editor")))
                    .into_any_element()
            }),
        ))
        .child(
            ui::panel(theme, "Brand terms")
                .h_32()
                .child(ui::placeholder(theme, "Spellings checked by captions and export pre-flight")),
        )
        .into_any_element()
}
