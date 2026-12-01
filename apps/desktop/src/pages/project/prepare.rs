//! Prepare: import, sync and transcribe.

use gpui::{AnyElement, div, prelude::*, px};

use crate::theme::Theme;
use crate::ui;

pub fn render(theme: &Theme) -> AnyElement {
    div()
        .flex()
        .size_full()
        .gap_3()
        .p_3()
        .child(
            div()
                .flex()
                .flex_col()
                .w(px(280.0))
                .gap_3()
                .child(
                    ui::panel(theme, "Sources")
                        .flex_1()
                        .child(ui::placeholder(theme, "Cameras, separate audio and B-roll"))
                        .child(div().p_2().child(ui::button(
                            theme,
                            "import",
                            "Import media",
                            true,
                        ))),
                )
                .child(ui::panel(theme, "Sync").h(px(200.0)).child(ui::placeholder(
                    theme,
                    "Align on timecode or matching audio; nudge offsets manually",
                ))),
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
                        .child(ui::placeholder(theme, "Synced multicam preview")),
                )
                .child(
                    ui::panel(theme, "Waveforms")
                        .h(px(140.0))
                        .child(ui::placeholder(
                            theme,
                            "Per-source waveforms on a shared clock",
                        )),
                ),
        )
        .child(
            ui::panel(theme, "Transcript")
                .w(px(340.0))
                .child(ui::placeholder(
                    theme,
                    "Speaker-labelled transcript; click a passage to jump to its footage",
                ))
                .child(
                    div()
                        .p_2()
                        .child(ui::button(theme, "transcribe", "Transcribe", false)),
                ),
        )
        .into_any_element()
}
