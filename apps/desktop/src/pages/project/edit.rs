//! Edit: build a storyline, then export clips or edit a rough cut.

use gpui::{AnyElement, Context, Div, div, prelude::*, px};

use crate::route::EditView;
use crate::theme::Theme;
use crate::ui;
use crate::workspace::Workspace;

pub fn render(theme: &Theme, view: EditView, cx: &mut Context<Workspace>) -> AnyElement {
    let view_switch = div()
        .flex()
        .gap_1()
        .child(
            ui::tab(theme, "edit-clips", "Export clips", view == EditView::Clips)
                .on_click(cx.listener(|this, _, _, cx| this.set_edit_view(EditView::Clips, cx))),
        )
        .child(
            ui::tab(
                theme,
                "edit-rough-cut",
                "Rough cut",
                view == EditView::RoughCut,
            )
            .on_click(cx.listener(|this, _, _, cx| this.set_edit_view(EditView::RoughCut, cx))),
        );

    div()
        .flex()
        .size_full()
        .gap_3()
        .p_3()
        .child(storyline_panel(theme, view_switch))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_3()
                .child(
                    ui::panel(theme, "Preview")
                        .flex_1()
                        .child(ui::placeholder(theme, "Video preview")),
                )
                .child(match view {
                    EditView::Clips => {
                        ui::panel(theme, "Selected clips")
                            .h(px(200.0))
                            .child(ui::placeholder(
                                theme,
                                "Clip batch, including vertical Shorts with auto-reframing",
                            ))
                    }
                    EditView::RoughCut => {
                        ui::panel(theme, "Timeline")
                            .h(px(220.0))
                            .child(ui::placeholder(
                                theme,
                                "Multitrack sequence: video, audio, music, overlays",
                            ))
                    }
                }),
        )
        .child(right_panel(theme, view))
        .into_any_element()
}

fn storyline_panel(theme: &Theme, view_switch: Div) -> Div {
    ui::panel(theme, "Transcript and storyline")
        .w(px(320.0))
        .child(div().p_2().child(view_switch))
        .children(
            [
                ("Hook", "Suggested opening moment"),
                ("Beat 1", "Linked source range"),
                ("Beat 2", "Linked source range"),
                ("Beat 3", "Linked source range"),
            ]
            .map(|(title, detail)| ui::list_row(theme, title, detail)),
        )
        .child(ui::placeholder(theme, "Transcript"))
}

fn right_panel(theme: &Theme, view: EditView) -> Div {
    match view {
        EditView::Clips => ui::panel(theme, "Clip export")
            .w(px(280.0))
            .child(ui::placeholder(
                theme,
                "Aspect ratios, captions, output settings",
            ))
            .child(
                div()
                    .p_2()
                    .child(ui::button(theme, "export-clips", "Export clips", true)),
            ),
        EditView::RoughCut => ui::panel(theme, "Polish")
            .w(px(280.0))
            .children(
                ["Intros", "Overlays", "Captions", "Music", "End screens"]
                    .map(|item| ui::list_row(theme, item, "")),
            )
            .child(
                ui::panel(theme, "AI suggestions")
                    .m_2()
                    .flex_1()
                    .child(ui::placeholder(theme, "Before/after with accept or undo")),
            ),
    }
}
