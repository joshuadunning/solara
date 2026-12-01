//! The root view: holds navigation state and draws the shell around each page.
//!
//! The window has no OS title bar. A full-width top bar runs across the whole
//! window, holding the window controls, navigation, page info and actions.
//! Below it, workspace pages get the sidebar and projects and standalone tools
//! get the library drawer.

use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px};

use crate::chrome;
use crate::icons::Icon;
use crate::motion::{self, Transition};
use crate::pages;
use crate::route::{EditView, Linking, ProjectMode, Route, Tool};
use crate::theme::{self, Mode, Theme, ThemeSettings};
use crate::ui;

const SIDEBAR_WIDTH: f32 = 220.0;
const SIDEBAR_COLLAPSED_WIDTH: f32 = 60.0;
/// Number of page destinations in the sidebar; utility items are numbered after them.
const SIDEBAR_ITEM_COUNT: usize = 8;

pub struct Workspace {
    pub route: Route,
    /// The Edit mode's current view, kept when switching modes.
    pub edit_view: EditView,
    /// Whether the library drawer is open in a project or standalone tool.
    pub library_open: bool,
    library_transition: Transition,
    /// Whether the workspace sidebar shows only icons.
    pub sidebar_collapsed: bool,
    sidebar_transition: Transition,
}

impl Workspace {
    pub fn new() -> Self {
        Self {
            route: Route::Home,
            edit_view: EditView::Clips,
            library_open: false,
            library_transition: Transition::default(),
            // Start compact: icons only until the user expands it.
            sidebar_collapsed: true,
            sidebar_transition: Transition::default(),
        }
    }

    pub fn navigate(&mut self, route: Route, cx: &mut Context<Self>) {
        self.route = route;
        cx.notify();
    }

    pub fn set_edit_view(&mut self, view: EditView, cx: &mut Context<Self>) {
        self.edit_view = view;
        cx.notify();
    }

    fn toggle_library(&mut self, cx: &mut Context<Self>) {
        self.library_open = !self.library_open;
        self.library_transition.start();
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        self.sidebar_transition.start();
        cx.notify();
    }

    fn toggle_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = theme::current_mode(window, cx).opposite();
        cx.set_global(ThemeSettings { mode: Some(next) });
        window.refresh();
    }

    /// Switches between light and dark. Shows the mode it will switch to.
    fn render_appearance_toggle(
        &self,
        theme: &Theme,
        mode: Mode,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (icon, label) = match mode {
            Mode::Dark => (Icon::Sun, "Light mode"),
            Mode::Light => (Icon::Moon, "Dark mode"),
        };
        ui::nav_item(
            theme,
            SIDEBAR_ITEM_COUNT,
            icon,
            label,
            false,
            self.sidebar_collapsed,
            self.sidebar_transition,
        )
        .on_click(cx.listener(|this, _, window, cx| this.toggle_appearance(window, cx)))
    }

    // Top bar

    /// The bar across the top of the window. Its empty space drags the window.
    fn render_top_bar(&self, theme: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let (leading, center, trailing) = match self.route {
            Route::Project(mode) => (
                self.project_leading(theme, cx),
                self.mode_bar(theme, mode, cx),
                self.document_trailing(theme, cx),
            ),
            Route::Standalone(tool) => (
                self.standalone_leading(theme, tool, cx),
                div(),
                self.document_trailing(theme, cx).child(ui::button(
                    theme,
                    "link-project",
                    "Link to project",
                    false,
                )),
            ),
            route => (div().child(title(route.title())), div(), div()),
        };

        chrome::drag_region(
            div()
                .relative()
                .flex()
                .flex_shrink_0()
                .items_center()
                .h(chrome::HEIGHT)
                .pl(chrome::leading_inset())
                .bg(theme.surface),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w(px(0.0))
                .items_center()
                .gap_2()
                .child(self.sidebar_toggle(theme, cx))
                .child(leading),
        )
        // Centred on the window, not on the space left over.
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(center),
        )
        .child(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .when(!cfg!(target_os = "windows"), |d| d.pr_3())
                .when(cfg!(target_os = "windows"), |d| d.pr_2())
                .child(trailing),
        )
        .child(chrome::window_controls(theme, window))
    }

    /// Sits beside the traffic lights on every screen.
    fn sidebar_toggle(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let label = if self.sidebar_collapsed {
            "Expand sidebar"
        } else {
            "Collapse sidebar"
        };
        ui::icon_button(theme, "sidebar-toggle", Icon::Sidebar, false)
            .tooltip(ui::tooltip(label))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
    }

    fn back_button(
        &self,
        theme: &Theme,
        to: Route,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        ui::icon_button(theme, "back", Icon::ChevronLeft, false)
            .tooltip(ui::tooltip(label))
            .on_click(cx.listener(move |this, _, _, cx| this.navigate(to, cx)))
    }

    fn project_leading(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(self.back_button(theme, Route::Projects, "Projects", cx))
            .child(title("Untitled project"))
            .child(status(theme, "Saved locally"))
    }

    fn standalone_leading(&self, theme: &Theme, tool: Tool, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            // Back to the section this type lives in.
            .child(self.back_button(theme, Route::Assets(tool), tool.plural(), cx))
            .child(title(format!("Untitled {}", tool.label().to_lowercase())))
            .child(ui::badge(theme, "Standalone"))
    }

    fn mode_bar(&self, theme: &Theme, current: ProjectMode, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .gap_1()
            .children(
                ProjectMode::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(index, mode)| {
                        ui::tab(theme, ("mode", index), mode.label(), mode == current).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.navigate(Route::Project(mode), cx)
                            }),
                        )
                    }),
            )
    }

    fn document_trailing(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_row_reverse()
            .items_center()
            .gap_2()
            .child(
                ui::icon_button(theme, "library-toggle", Icon::Library, self.library_open)
                    .tooltip(ui::tooltip("Library"))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_library(cx))),
            )
    }

    // Body

    fn render_sidebar(&self, theme: &Theme, mode: Mode, cx: &mut Context<Self>) -> AnyElement {
        // Grouped as: start, asset types, shared workspace resources.
        const ITEMS: [(&str, Icon, Route); SIDEBAR_ITEM_COUNT] = [
            ("Home", Icon::Home, Route::Home),
            ("Projects", Icon::Projects, Route::Projects),
            ("Intros", Icon::Intro, Route::Assets(Tool::Intro)),
            ("Motion graphics", Icon::Motion, Route::Assets(Tool::Motion)),
            (
                "Thumbnails",
                Icon::Thumbnail,
                Route::Assets(Tool::Thumbnail),
            ),
            ("Library", Icon::Library, Route::Library),
            ("Templates", Icon::Templates, Route::Templates),
            ("Brand kit", Icon::BrandKit, Route::BrandKit),
        ];
        const GROUP_STARTS: [usize; 2] = [2, 5];

        let collapsed = self.sidebar_collapsed;
        let transition = self.sidebar_transition;
        let (from, to) = if collapsed {
            (SIDEBAR_WIDTH, SIDEBAR_COLLAPSED_WIDTH)
        } else {
            (SIDEBAR_COLLAPSED_WIDTH, SIDEBAR_WIDTH)
        };

        let sidebar =
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .h_full()
                .gap_1()
                .p_3()
                .overflow_hidden()
                .bg(theme.surface)
                .children(ITEMS.into_iter().enumerate().flat_map(
                    |(index, (label, icon, route))| {
                        let gap = GROUP_STARTS
                            .contains(&index)
                            .then(|| div().h_3().into_any_element());
                        let item = ui::nav_item(
                            theme,
                            index,
                            icon,
                            label,
                            self.route.section() == route,
                            collapsed,
                            transition,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.navigate(route, cx)))
                        .into_any_element();
                        gap.into_iter().chain([item])
                    },
                ))
                .child(div().flex_1())
                .child(self.render_appearance_toggle(theme, mode, cx))
                // No accounts yet; this marks where sign-in and the account menu will go.
                .child(ui::nav_item(
                    theme,
                    ITEMS.len() + 1,
                    Icon::Account,
                    "Not signed in",
                    false,
                    collapsed,
                    transition,
                ));

        motion::width(sidebar, "sidebar", transition, px(from), px(to))
    }

    fn render_library_drawer(&self, theme: &Theme) -> AnyElement {
        if !self.library_open && !self.library_transition.is_running() {
            return div().into_any_element();
        }
        let open = px(pages::library::DRAWER_WIDTH);
        let (from, to) = if self.library_open {
            (px(0.0), open)
        } else {
            (open, px(0.0))
        };
        let container = div()
            .flex()
            .flex_shrink_0()
            .h_full()
            .overflow_hidden()
            .child(pages::library::drawer(theme));
        motion::width(
            container,
            "library-drawer",
            self.library_transition,
            from,
            to,
        )
    }

    fn render_page(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        match self.route {
            Route::Home => pages::home::render(theme, cx),
            Route::Projects => pages::projects::render(theme, cx),
            Route::Assets(tool) => pages::assets::render(theme, tool, cx),
            Route::Library => pages::library::render(theme),
            Route::Templates => pages::templates::render(theme),
            Route::BrandKit => pages::brand_kit::render(theme),
            Route::Project(mode) => match mode {
                ProjectMode::Prepare => pages::project::prepare::render(theme),
                ProjectMode::Edit => pages::project::edit::render(theme, self.edit_view, cx),
                ProjectMode::Intro => pages::intro::render(theme, Linking::Project),
                ProjectMode::Motion => pages::motion::render(theme, Linking::Project),
                ProjectMode::Thumbnail => pages::thumbnail::render(theme, Linking::Project),
                ProjectMode::Export => pages::project::export::render(theme),
            },
            Route::Standalone(tool) => match tool {
                Tool::Intro => pages::intro::render(theme, Linking::Standalone),
                Tool::Motion => pages::motion::render(theme, Linking::Standalone),
                Tool::Thumbnail => pages::thumbnail::render(theme, Linking::Standalone),
            },
        }
    }
}

fn title(text: impl Into<gpui::SharedString>) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .truncate()
        .child(text.into())
}

fn status(theme: &Theme, text: &'static str) -> impl IntoElement {
    div().text_xs().text_color(theme.muted).child(text)
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = theme::current_mode(window, cx);
        let theme = Theme::for_mode(mode);
        let page = div()
            .flex()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .child(self.render_page(&theme, cx));

        // The sidebar stays on every screen; the library drawer belongs to
        // projects and standalone tools.
        let body = div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .child(self.render_sidebar(&theme, mode, cx))
            .child(page)
            .when(
                matches!(self.route, Route::Project(_) | Route::Standalone(_)),
                |d| d.child(self.render_library_drawer(&theme)),
            );

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.background)
            .text_color(theme.text)
            .font_family(".SystemUIFont")
            .child(self.render_top_bar(&theme, window, cx))
            .child(body)
    }
}
