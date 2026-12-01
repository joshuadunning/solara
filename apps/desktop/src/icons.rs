//! Solara's line icons, embedded in the binary and served to GPUI's `svg()`.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString, Svg, svg};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Home,
    Projects,
    Library,
    Templates,
    BrandKit,
    Sidebar,
    ChevronLeft,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
    Sun,
    Moon,
    Account,
    Intro,
    Motion,
    Thumbnail,
}

impl Icon {
    const ALL: [Icon; 17] = [
        Icon::Home,
        Icon::Projects,
        Icon::Library,
        Icon::Templates,
        Icon::BrandKit,
        Icon::Sidebar,
        Icon::ChevronLeft,
        Icon::WindowMinimize,
        Icon::WindowMaximize,
        Icon::WindowRestore,
        Icon::WindowClose,
        Icon::Sun,
        Icon::Moon,
        Icon::Account,
        Icon::Intro,
        Icon::Motion,
        Icon::Thumbnail,
    ];

    fn path(self) -> &'static str {
        match self {
            Icon::Home => "icons/home.svg",
            Icon::Projects => "icons/projects.svg",
            Icon::Library => "icons/library.svg",
            Icon::Templates => "icons/templates.svg",
            Icon::BrandKit => "icons/brand-kit.svg",
            Icon::Sidebar => "icons/sidebar.svg",
            Icon::ChevronLeft => "icons/chevron-left.svg",
            Icon::WindowMinimize => "icons/window-minimize.svg",
            Icon::WindowMaximize => "icons/window-maximize.svg",
            Icon::WindowRestore => "icons/window-restore.svg",
            Icon::WindowClose => "icons/window-close.svg",
            Icon::Sun => "icons/sun.svg",
            Icon::Moon => "icons/moon.svg",
            Icon::Account => "icons/account.svg",
            Icon::Intro => "icons/intro.svg",
            Icon::Motion => "icons/motion.svg",
            Icon::Thumbnail => "icons/thumbnail.svg",
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Icon::Home => include_bytes!("../assets/icons/home.svg"),
            Icon::Projects => include_bytes!("../assets/icons/projects.svg"),
            Icon::Library => include_bytes!("../assets/icons/library.svg"),
            Icon::Templates => include_bytes!("../assets/icons/templates.svg"),
            Icon::BrandKit => include_bytes!("../assets/icons/brand-kit.svg"),
            Icon::Sidebar => include_bytes!("../assets/icons/sidebar.svg"),
            Icon::ChevronLeft => include_bytes!("../assets/icons/chevron-left.svg"),
            Icon::WindowMinimize => include_bytes!("../assets/icons/window-minimize.svg"),
            Icon::WindowMaximize => include_bytes!("../assets/icons/window-maximize.svg"),
            Icon::WindowRestore => include_bytes!("../assets/icons/window-restore.svg"),
            Icon::WindowClose => include_bytes!("../assets/icons/window-close.svg"),
            Icon::Sun => include_bytes!("../assets/icons/sun.svg"),
            Icon::Moon => include_bytes!("../assets/icons/moon.svg"),
            Icon::Account => include_bytes!("../assets/icons/account.svg"),
            Icon::Intro => include_bytes!("../assets/icons/intro.svg"),
            Icon::Motion => include_bytes!("../assets/icons/motion.svg"),
            Icon::Thumbnail => include_bytes!("../assets/icons/thumbnail.svg"),
        }
    }

    /// An `svg()` element for this icon. Size it and set `text_color` to tint it.
    pub fn element(self) -> Svg {
        svg().path(self.path())
    }
}

/// Serves the embedded icons to GPUI.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::ALL
            .into_iter()
            .find(|icon| icon.path() == path)
            .map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .into_iter()
            .map(Icon::path)
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}
