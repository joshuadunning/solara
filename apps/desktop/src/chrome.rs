//! Window chrome drawn inside the app: there is no separate title bar.
//!
//! On macOS the native traffic lights sit over the app's top row. On Windows
//! Solara draws its own minimize, maximize and close buttons.

use gpui::{
    Div, MouseButton, Pixels, Point, Stateful, Window, WindowControlArea, div, point, prelude::*,
    px,
};

use crate::icons::Icon;
use crate::theme::Theme;

/// Height of the top row that holds the window controls.
pub const HEIGHT: Pixels = px(44.0);

/// Where macOS draws its traffic lights, centred in the top row.
pub fn traffic_light_position() -> Point<Pixels> {
    point(px(16.0), px(15.0))
}

/// Horizontal space the traffic lights take at the left of the top row.
pub fn leading_inset() -> Pixels {
    if cfg!(target_os = "macos") {
        px(78.0)
    } else {
        px(12.0)
    }
}

/// Makes `element` drag the window, and zoom it on double-click like a title bar.
pub fn drag_region(element: Div) -> Div {
    element
        .window_control_area(WindowControlArea::Drag)
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if cfg!(target_os = "macos") && event.click_count == 2 {
                window.titlebar_double_click();
            }
        })
}

/// Minimize, maximize and close buttons. Empty on macOS, which draws its own.
pub fn window_controls(theme: &Theme, window: &Window) -> Div {
    let controls = div().flex().h_full();
    if !cfg!(target_os = "windows") {
        return controls;
    }
    let maximize_icon = if window.is_maximized() {
        Icon::WindowRestore
    } else {
        Icon::WindowMaximize
    };
    controls
        .child(control(
            theme,
            "window-min",
            Icon::WindowMinimize,
            WindowControlArea::Min,
        ))
        .child(control(
            theme,
            "window-max",
            maximize_icon,
            WindowControlArea::Max,
        ))
        .child(control(
            theme,
            "window-close",
            Icon::WindowClose,
            WindowControlArea::Close,
        ))
}

fn control(theme: &Theme, id: &'static str, icon: Icon, area: WindowControlArea) -> Stateful<Div> {
    let (hover_bg, hover_fg) = match area {
        WindowControlArea::Close => (gpui::rgb(0xc42b1c).into(), gpui::white()),
        _ => (theme.hover, theme.text),
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(46.0))
        .h_full()
        .text_color(theme.muted)
        .window_control_area(area)
        .occlude()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .child(icon.element().size(px(16.0)).text_color(theme.muted))
}
