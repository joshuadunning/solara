//! Thumbnail creator: 1280×720 thumbnails with variants and a feed preview.

use gpui::{AnyElement, div, prelude::*, px};

use crate::route::Linking;
use crate::theme::Theme;
use crate::ui;

pub fn render(theme: &Theme, linking: Linking) -> AnyElement {
    let (source_title, source_body) = match linking {
        Linking::Project => (
            "From this episode",
            "Expressive frames (such as the hook moment) and title ideas from the storyline",
        ),
        Linking::Standalone => (
            "Start from",
            "Upload a photo, write a prompt or pick a library style",
        ),
    };

    div()
        .flex()
        .size_full()
        .gap_3()
        .p_3()
        .child(
            ui::panel(theme, source_title)
                .w(px(280.0))
                .child(ui::placeholder(theme, source_body)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_3()
                .child(
                    ui::panel(theme, "Variants").flex_1().child(
                        div()
                            .flex()
                            .flex_1()
                            .children(["A", "B", "C"].map(|v| {
                                ui::placeholder(theme, format!("Variant {v} · 1280×720"))
                            })),
                    ),
                )
                .child(
                    ui::panel(theme, "Feed preview")
                        .h(px(140.0))
                        .child(ui::placeholder(
                            theme,
                            "How each variant reads at small size",
                        )),
                ),
        )
        .child(
            ui::panel(theme, "Layers")
                .w(px(260.0))
                .children(
                    ["Subject cut-out", "Text", "Brand badge", "Background"]
                        .map(|layer| ui::list_row(theme, layer, "")),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .p_2()
                        .child(ui::button(theme, "export-png", "Export PNG", true)),
                ),
        )
        .into_any_element()
}
