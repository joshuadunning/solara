mod chrome;
mod icons;
mod motion;
mod pages;
mod route;
mod theme;
mod ui;
mod workspace;

use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};

use workspace::Workspace;

fn main() {
    Application::new()
        .with_assets(icons::Assets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);

            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Solara".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(chrome::traffic_light_position()),
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    window
                        .observe_window_appearance(|window, _| window.refresh())
                        .detach();
                    cx.new(|_| Workspace::new())
                },
            )
            .expect("failed to open the Solara window");

            cx.activate(true);
        });
}
