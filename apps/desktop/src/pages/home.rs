//! Home: the four starting points and recent work.

use gpui::{AnyElement, Context, FontWeight, div, prelude::*};

use crate::route::{ProjectMode, Route, Tool};
use crate::theme::Theme;
use crate::ui;
use crate::workspace::Workspace;

pub fn render(theme: &Theme, cx: &mut Context<Workspace>) -> AnyElement {
    let starts = [
        (
            "New project",
            "Turn a podcast, livestream or multicam recording into clips or a rough cut.",
            Route::Project(ProjectMode::Prepare),
        ),
        (
            "New thumbnail",
            "Start from a photo, a prompt or a library style.",
            Route::Standalone(Tool::Thumbnail),
        ),
        (
            "New motion graphic",
            "Lower-thirds, callouts, end screens and more in your saved styles.",
            Route::Standalone(Tool::Motion),
        ),
        (
            "New intro",
            "A reusable channel intro, logo sting or title sequence.",
            Route::Standalone(Tool::Intro),
        ),
    ];

    let hover = theme.hover;
    let start_cards = starts
        .into_iter()
        .enumerate()
        .map(|(index, (title, description, route))| {
            ui::card(theme, title, description)
                .id(("start", index))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| this.navigate(route, cx)))
                .into_any_element()
        });

    ui::page("home")
        .child(ui::page_header(
            theme,
            "Welcome to Solara",
            "Turn long recordings into publishable videos, then finish them with intros, motion graphics and thumbnails.",
        ))
        .child(ui::grid(4, start_cards))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Recent"),
        )
        .child(
            ui::panel(theme, "Projects and documents")
                .h_48()
                .child(ui::placeholder(theme, "Recent projects and standalone documents")),
        )
        .into_any_element()
}
