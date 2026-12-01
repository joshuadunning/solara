//! Small layout pieces shared by every page.

use gpui::{
    AnyElement, AnyView, App, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px,
};

use crate::icons::Icon;
use crate::motion;
use crate::theme::Theme;

/// Page heading with a one-line description.
pub fn page_header(
    theme: &Theme,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.muted)
                .child(description.into()),
        )
}

/// A scrollable page body with standard padding.
pub fn page(id: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_6()
        .p_8()
}

/// A titled panel; the body fills the remaining space.
pub fn panel(theme: &Theme, title: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(theme.surface)
        .rounded_lg()
        .child(
            div()
                .flex_shrink_0()
                .px_3()
                .pt_3()
                .pb_1()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.muted)
                .child(title.into()),
        )
}

/// A tinted box standing in for a feature that isn't built yet.
pub fn placeholder(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .m_2()
        .p_4()
        .bg(theme.raised.opacity(0.6))
        .rounded_md()
        .text_xs()
        .text_color(theme.muted)
        .child(label.into())
}

/// A card with a title and description, used in grids.
pub fn card(
    theme: &Theme,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .bg(theme.surface)
        .rounded_lg()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.muted)
                .child(description.into()),
        )
}

/// A row of items in a list, such as a library asset or pre-flight check.
pub fn list_row(
    theme: &Theme,
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .justify_between()
        .items_center()
        .gap_4()
        .px_3()
        .py_2()
        .text_sm()
        .child(div().truncate().child(title.into()))
        .child(
            div()
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.muted)
                .child(detail.into()),
        )
}

/// A small rounded label.
pub fn badge(theme: &Theme, label: impl Into<SharedString>) -> Div {
    div()
        .px_2()
        .py(px(2.0))
        .rounded_md()
        .bg(theme.raised)
        .text_xs()
        .text_color(theme.muted)
        .child(label.into())
}

/// A clickable button. Attach behavior with `.on_click`.
pub fn button(
    theme: &Theme,
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
) -> gpui::Stateful<Div> {
    let (bg, fg, hover) = if primary {
        (theme.accent, theme.on_accent, theme.accent.opacity(0.85))
    } else {
        (theme.raised, theme.text, theme.hover)
    };
    div()
        .id(id.into())
        .flex_shrink_0()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(bg)
        .text_color(fg)
        .text_sm()
        .cursor_pointer()
        .occlude()
        .hover(move |s| s.bg(hover))
        .child(label.into())
}

/// A segmented-control style tab.
pub fn tab(
    theme: &Theme,
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> gpui::Stateful<Div> {
    let hover = theme.hover;
    div()
        .id(id.into())
        .px_3()
        .py_1()
        .rounded_md()
        .text_sm()
        .cursor_pointer()
        .occlude()
        .when(selected, |d| {
            d.bg(theme.selected).font_weight(FontWeight::MEDIUM)
        })
        .when(!selected, |d| {
            d.text_color(theme.muted).hover(move |s| s.bg(hover))
        })
        .child(label.into())
}

/// A responsive grid of cards.
pub fn grid(columns: u16, children: impl IntoIterator<Item = AnyElement>) -> Div {
    div().grid().grid_cols(columns).gap_3().children(children)
}

/// A sidebar destination. The icon stays put while the sidebar animates; the
/// label fades and is clipped, so collapsing leaves just the icon.
pub fn nav_item(
    theme: &Theme,
    index: usize,
    icon: Icon,
    label: &'static str,
    selected: bool,
    collapsed: bool,
    transition: motion::Transition,
) -> gpui::Stateful<Div> {
    let hover = theme.hover;
    let color = if selected { theme.text } else { theme.muted };
    let label_element = div().flex_shrink_0().whitespace_nowrap().child(label);
    div()
        .id(("sidebar", index))
        .flex()
        .items_center()
        .gap_2()
        .h(px(36.0))
        // Centres the 18px icon in the 36px-wide collapsed item.
        .px(px(9.0))
        .overflow_hidden()
        .rounded_md()
        .text_sm()
        .text_color(color)
        .cursor_pointer()
        .occlude()
        .when(collapsed, |d| d.tooltip(tooltip(label)))
        .when(selected, |d| {
            d.bg(theme.selected).font_weight(FontWeight::MEDIUM)
        })
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(
            icon.element()
                .flex_shrink_0()
                .size(px(18.0))
                .text_color(color),
        )
        .child(motion::fade(
            label_element,
            ("nav-label", index),
            transition,
            !collapsed,
        ))
}

/// A square button showing only an icon. Pair it with `.tooltip`.
pub fn icon_button(
    theme: &Theme,
    id: impl Into<gpui::ElementId>,
    icon: Icon,
    selected: bool,
) -> gpui::Stateful<Div> {
    let hover = theme.hover;
    div()
        .id(id.into())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(32.0))
        .rounded_md()
        .cursor_pointer()
        .occlude()
        .when(selected, |d| d.bg(theme.selected))
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(icon.element().size(px(18.0)).text_color(theme.muted))
}

/// Builds a hover tooltip showing `label`, for use with `.tooltip(...)`.
pub fn tooltip(label: &'static str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| Tooltip(label.into())).into()
}

struct Tooltip(SharedString);

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(theme.raised)
            .shadow_md()
            .text_xs()
            .text_color(theme.text)
            .font_family(".SystemUIFont")
            .child(self.0.clone())
    }
}
