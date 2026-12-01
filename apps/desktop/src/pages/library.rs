//! Library: reusable assets and saved styles, as a page and as a drawer.

use gpui::{AnyElement, FontWeight, div, prelude::*, px};

use crate::theme::Theme;
use crate::ui;

const CATEGORIES: [(&str, &str); 8] = [
    (
        "Logos",
        "Brand marks used by badges, stings and end screens",
    ),
    ("Sound effects", "Whooshes, hits and risers"),
    ("Music beds", "Tracks with licensing details"),
    ("Fonts", "Typefaces available to every tool"),
    (
        "Motion styles",
        "Saved lower-third, callout and title styles",
    ),
    ("Intro styles", "Cold open and channel intro looks"),
    ("Thumbnail styles", "Layouts, text treatments and badges"),
    ("Templates", "Project rules shared across projects"),
];

pub fn render(theme: &Theme) -> AnyElement {
    ui::page("library")
        .child(ui::page_header(
            theme,
            "Library",
            "Assets and styles shared by every tool. Editing a shared item updates everything that uses it on its next render.",
        ))
        .child(ui::grid(
            4,
            CATEGORIES.map(|(title, description)| {
                ui::card(theme, title, description).into_any_element()
            }),
        ))
        .child(
            ui::panel(theme, "Selected asset")
                .h_48()
                .child(ui::placeholder(theme, "Preview and \"Used in\" list for the selected asset")),
        )
        .into_any_element()
}

/// Width of the library drawer when open.
pub const DRAWER_WIDTH: f32 = 300.0;

/// The library drawer's contents, opened from any project mode or standalone
/// tool. The workspace animates the container around it.
pub fn drawer(theme: &Theme) -> impl IntoElement {
    div()
        .id("library-drawer")
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(DRAWER_WIDTH))
        .h_full()
        .overflow_y_scroll()
        .bg(theme.surface)
        .child(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .h(px(40.0))
                .px_3()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Library"),
        )
        .children(CATEGORIES.map(|(title, _)| ui::list_row(theme, title, "0 items")))
}
