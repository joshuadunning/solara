//! Neutral light and dark palettes. Follows the system appearance until the
//! user picks light or dark with the switcher in the sidebar.

use gpui::{App, Global, Hsla, Window, WindowAppearance, rgb};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    fn from_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Mode::Dark,
            WindowAppearance::Light | WindowAppearance::VibrantLight => Mode::Light,
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Mode::Light => Mode::Dark,
            Mode::Dark => Mode::Light,
        }
    }
}

/// The user's appearance choice. `None` follows the system.
#[derive(Default)]
pub struct ThemeSettings {
    pub mode: Option<Mode>,
}

impl Global for ThemeSettings {}

/// The mode in effect for `window`.
pub fn current_mode(window: &Window, cx: &App) -> Mode {
    cx.try_global::<ThemeSettings>()
        .and_then(|settings| settings.mode)
        .unwrap_or_else(|| Mode::from_appearance(window.appearance()))
}

#[derive(Clone, Copy)]
pub struct Theme {
    /// The page area.
    pub background: Hsla,
    /// The frame around the page (top bar, sidebar, drawer) and panels.
    pub surface: Hsla,
    /// Cards, placeholders and secondary buttons.
    pub raised: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
}

impl Theme {
    pub fn current(window: &Window, cx: &App) -> Self {
        Self::for_mode(current_mode(window, cx))
    }

    pub fn for_mode(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self {
                background: rgb(0x212121).into(),
                surface: rgb(0x181818).into(),
                raised: rgb(0x2a2a2a).into(),
                hover: rgb(0x303030).into(),
                selected: rgb(0x393939).into(),
                text: rgb(0xececec).into(),
                muted: rgb(0x9b9b9b).into(),
                accent: rgb(0xececec).into(),
                on_accent: rgb(0x212121).into(),
            },
            Mode::Light => Self {
                background: rgb(0xffffff).into(),
                surface: rgb(0xf7f7f7).into(),
                raised: rgb(0xeeeeee).into(),
                hover: rgb(0xe9e9e9).into(),
                selected: rgb(0xe2e2e2).into(),
                text: rgb(0x0d0d0d).into(),
                muted: rgb(0x6b6b6b).into(),
                accent: rgb(0x0d0d0d).into(),
                on_accent: rgb(0xffffff).into(),
            },
        }
    }
}
