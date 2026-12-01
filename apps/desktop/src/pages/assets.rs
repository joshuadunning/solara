//! An asset-type section: every intro, motion graphic or thumbnail in the
//! workspace, the projects each one is used in, and the instructions that
//! steer how Solara makes that type.

use gpui::{AnyElement, Context, Div, div, prelude::*, px};

use crate::route::{Route, Tool};
use crate::theme::Theme;
use crate::ui;
use crate::workspace::Workspace;

struct Section {
    description: &'static str,
    empty: &'static str,
    /// Type-specific instructions Solara follows when creating or suggesting this type.
    instructions: [(&'static str, &'static str); 4],
}

fn section(tool: Tool) -> Section {
    match tool {
        Tool::Intro => Section {
            description: "Episode cold opens and reusable channel intros. Each intro lists the projects it opens.",
            empty: "No intros yet. Make a channel intro here, or a cold open from a project's Intro mode.",
            instructions: [
                (
                    "Cold open pacing",
                    "Length, number of quotes, how fast to cut",
                ),
                (
                    "Quote selection",
                    "What makes a strong line for this channel",
                ),
                ("Music", "Default beds and how cuts snap to hits"),
                ("Title card", "Closing card text and style"),
            ],
        },
        Tool::Motion => Section {
            description: "Lower-thirds, callouts, quote cards, end screens and other overlays. Each graphic lists the projects it appears in.",
            empty: "No motion graphics yet. Describe one here, or accept suggestions in a project's Motion mode.",
            instructions: [
                ("Default styles", "Which saved styles to reach for first"),
                ("What to call out", "Names, numbers, companies, key claims"),
                ("Placement", "How often graphics appear and where on screen"),
                ("Depth", "When to use 2D, 2.5D or 3D"),
            ],
        },
        Tool::Thumbnail => Section {
            description: "1280×720 thumbnails and their variants. Each thumbnail lists the project it was made for.",
            empty: "No thumbnails yet. Start from a photo or prompt here, or from a frame in a project's Thumbnail mode.",
            instructions: [
                ("Layout", "Subject placement and text position"),
                ("Text", "Length and tone of thumbnail text"),
                ("Frames", "What makes an expressive frame"),
                ("Variants", "How many to make and how they differ"),
            ],
        },
    }
}

pub fn render(theme: &Theme, tool: Tool, cx: &mut Context<Workspace>) -> AnyElement {
    let section = section(tool);
    let new_label = format!("New {}", tool.label().to_lowercase());

    ui::page("assets")
        .child(
            div()
                .flex()
                .justify_between()
                .items_start()
                .gap_4()
                .child(ui::page_header(theme, tool.plural(), section.description))
                .child(ui::button(theme, "new-asset", new_label, true).on_click(
                    cx.listener(move |this, _, _, cx| this.navigate(Route::Standalone(tool), cx)),
                )),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .gap_4()
                .child(
                    ui::panel(theme, tool.plural())
                        .flex_1()
                        .child(columns(theme))
                        .child(ui::placeholder(theme, section.empty)),
                )
                .child(
                    ui::panel(theme, "Instructions")
                        .w(px(340.0))
                        .flex_shrink_0()
                        .children(
                            section
                                .instructions
                                .map(|(title, detail)| ui::list_row(theme, title, detail)),
                        ),
                ),
        )
        .into_any_element()
}

/// Column headings for the asset list.
fn columns(theme: &Theme) -> Div {
    div()
        .flex()
        .gap_4()
        .px_3()
        .py_1()
        .text_xs()
        .text_color(theme.muted)
        .child(div().flex_1().child("Name"))
        .child(div().w(px(200.0)).child("Used in"))
        .child(div().w(px(100.0)).child("Updated"))
}
