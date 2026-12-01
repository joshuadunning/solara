//! Projects: every podcast, livestream or set of source files in the workspace.

use gpui::{AnyElement, Context, div, prelude::*};

use crate::route::{ProjectMode, Route};
use crate::theme::Theme;
use crate::ui;
use crate::workspace::Workspace;

pub fn render(theme: &Theme, cx: &mut Context<Workspace>) -> AnyElement {
    ui::page("projects")
        .child(
            div()
                .flex()
                .justify_between()
                .items_start()
                .child(ui::page_header(
                    theme,
                    "Projects",
                    "Each project holds its sources, transcript, storyline and edits, and references every intro, motion graphic and thumbnail it uses.",
                ))
                .child(
                    ui::button(theme, "new-project", "New project", true).on_click(cx.listener(
                        |this, _, _, cx| this.navigate(Route::Project(ProjectMode::Prepare), cx),
                    )),
                ),
        )
        .child(
            ui::panel(theme, "All projects")
                .flex_1()
                .child(ui::placeholder(
                    theme,
                    "Project list: name, sources, duration, last edited, and counts of the intros, motion graphics and thumbnails it uses",
                )),
        )
        .into_any_element()
}
