//! The window's colour scheme (`theme` in the launcher's own settings): Mothercore's navy and
//! coral, or the near-black violet-grey of the Dora launcher. Every colour the window paints —
//! the panels, the cards, the buttons and the hero banner — is read from here while a frame is
//! drawn, so the choice recolours the whole window and not only egui's own widgets.

use eframe::egui::Color32;
use std::cell::RefCell;

/// One colour scheme: the window's own colours, plus the two that only the hero artwork needs.
#[derive(Clone, Copy)]
pub struct Theme {
    pub base: Color32,
    pub side: Color32,
    pub page: Color32,
    pub card: Color32,
    pub card_line: Color32,
    pub field: Color32,
    pub field_hover: Color32,
    pub field_down: Color32,
    pub field_line: Color32,
    pub field_off: Color32,
    pub text: Color32,
    pub sub: Color32,
    pub dim: Color32,
    pub white: Color32,
    pub line: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_down: Color32,
    pub cyan: Color32,
    pub cyan_hover: Color32,
    pub off: Color32,
    pub focus: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
    pub nav_hover: Color32,
    pub nav_sel: Color32,
    pub nav_text: Color32,
    pub nav_icon: Color32,
    pub nav_hint: Color32,
    pub banner_text: Color32,
    pub keycap: Color32,
    /// The tint the hero artwork is drawn with: white leaves it as it was painted.
    pub hero_tint: Color32,
}

/// Mothercore's navy and coral, the scheme the launcher began with.
pub const MOTHERCORE: Theme = Theme {
    base: Color32::from_rgb(10, 16, 25),
    side: Color32::from_rgb(13, 21, 32),
    page: Color32::from_rgb(16, 25, 37),
    card: Color32::from_rgb(20, 32, 48),
    card_line: Color32::from_rgb(38, 57, 80),
    field: Color32::from_rgb(26, 40, 58),
    field_hover: Color32::from_rgb(34, 52, 75),
    field_down: Color32::from_rgb(20, 32, 48),
    field_line: Color32::from_rgb(50, 74, 102),
    field_off: Color32::from_rgb(20, 30, 44),
    text: Color32::from_rgb(236, 243, 250),
    sub: Color32::from_rgb(144, 168, 192),
    dim: Color32::from_rgb(102, 124, 148),
    white: Color32::from_rgb(255, 255, 255),
    line: Color32::from_rgb(32, 48, 68),
    accent: Color32::from_rgb(242, 108, 91),
    accent_hover: Color32::from_rgb(255, 128, 110),
    accent_down: Color32::from_rgb(206, 82, 68),
    cyan: Color32::from_rgb(56, 232, 255),
    cyan_hover: Color32::from_rgb(96, 242, 255),
    off: Color32::from_rgb(42, 56, 74),
    focus: Color32::from_rgb(56, 232, 255),
    good: Color32::from_rgb(52, 211, 153),
    warn: Color32::from_rgb(245, 196, 66),
    bad: Color32::from_rgb(242, 92, 92),
    nav_hover: Color32::from_rgb(19, 30, 46),
    nav_sel: Color32::from_rgb(23, 37, 55),
    nav_text: Color32::from_rgb(204, 219, 234),
    nav_icon: Color32::from_rgb(176, 196, 216),
    nav_hint: Color32::from_rgb(124, 148, 174),
    banner_text: Color32::from_rgb(208, 224, 240),
    keycap: Color32::from_rgb(64, 90, 118),
    hero_tint: Color32::from_rgb(255, 255, 255),
};

/// The near-black violet-grey of the Dora launcher.
pub const DORA: Theme = Theme {
    base: Color32::from_rgb(16, 15, 22),
    side: Color32::from_rgb(20, 19, 28),
    page: Color32::from_rgb(24, 23, 32),
    card: Color32::from_rgb(29, 28, 39),
    card_line: Color32::from_rgb(52, 50, 68),
    field: Color32::from_rgb(36, 35, 48),
    field_hover: Color32::from_rgb(45, 44, 60),
    field_down: Color32::from_rgb(29, 28, 39),
    field_line: Color32::from_rgb(62, 59, 82),
    field_off: Color32::from_rgb(29, 28, 39),
    text: Color32::from_rgb(233, 231, 242),
    sub: Color32::from_rgb(168, 162, 186),
    dim: Color32::from_rgb(122, 117, 140),
    white: Color32::from_rgb(255, 255, 255),
    line: Color32::from_rgb(38, 36, 50),
    accent: Color32::from_rgb(124, 108, 220),
    accent_hover: Color32::from_rgb(142, 128, 236),
    accent_down: Color32::from_rgb(96, 84, 190),
    cyan: Color32::from_rgb(167, 152, 255),
    cyan_hover: Color32::from_rgb(188, 176, 255),
    off: Color32::from_rgb(54, 51, 70),
    focus: Color32::from_rgb(167, 152, 255),
    good: Color32::from_rgb(52, 211, 153),
    warn: Color32::from_rgb(245, 196, 66),
    bad: Color32::from_rgb(242, 92, 92),
    nav_hover: Color32::from_rgb(32, 31, 44),
    nav_sel: Color32::from_rgb(38, 36, 52),
    nav_text: Color32::from_rgb(226, 223, 238),
    nav_icon: Color32::from_rgb(186, 180, 206),
    nav_hint: Color32::from_rgb(140, 135, 162),
    banner_text: Color32::from_rgb(222, 219, 236),
    keycap: Color32::from_rgb(80, 76, 104),
    hero_tint: Color32::from_rgb(205, 195, 255),
};

thread_local! {
    static CURRENT: RefCell<Theme> = const { RefCell::new(MOTHERCORE) };
}

/// The scheme this frame is drawn in.
pub fn current() -> Theme {
    CURRENT.with(|c| *c.borrow())
}

/// Makes `theme` the scheme: `dora` for the violet-grey one, anything else for Mothercore's.
pub fn set(theme: &str) {
    CURRENT.with(|c| *c.borrow_mut() = if theme == "dora" { DORA } else { MOTHERCORE });
}

/// `c` at the alpha `a` of 255, as the window's overlays are painted.
pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

macro_rules! colours {
    ($($name:ident),+ $(,)?) => {
        $(
            /// The current scheme's colour of this name.
            #[allow(dead_code)]
            pub fn $name() -> Color32 {
                current().$name
            }
        )+
    };
}

colours!(
    base,
    side,
    page,
    card,
    card_line,
    field,
    field_hover,
    field_down,
    field_line,
    field_off,
    text,
    sub,
    dim,
    white,
    line,
    accent,
    accent_hover,
    accent_down,
    cyan,
    cyan_hover,
    off,
    focus,
    good,
    warn,
    bad,
    nav_hover,
    nav_sel,
    nav_text,
    nav_icon,
    nav_hint,
    banner_text,
    keycap,
    hero_tint,
);
