//! The settings menu's new look, as Darner's F1 menu draws it: the whole
//! picture in a plum gradient, the tabs along the top, the rows of the tab
//! on the left and what the row picked does on the right. The rows, their
//! values and what changing them does are the menu's (`super::menu`); this
//! file says which tab and section a row is in and how it all looks.
//!
//! Painted on the processor with GDI (Bahnschrift and Verdana) into a
//! picture the size of the output only when something changes, and blended
//! over the game by each pixel's alpha (`mothercore_gpu::overlay`): the
//! background 20% see-through, the text and the controls solid. The layout
//! is that of a 1920 x 1080 reference, scaled and kept in a 16:9 area in
//! the middle. M switches to the classic panel; if the picture cannot be
//! painted the classic panel is shown instead.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Arc;

use mothercore_game::settings::{Page, When};

use crate::modules::gameinput::mouse;

use super::State;
use super::menu::{self, BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RESET, RESET_ALL, RIGHT, UP};

/// Where the cursor is in the new look.
#[derive(Default)]
pub(super) struct Place {
    tab: usize,
    /// Per tab: the row picked (an index into the tab's rows).
    row: Vec<usize>,
    /// Per tab, the list's vertical offset in the 1920 × 1080 reference layout.
    scroll: Vec<f32>,
    /// Asking whether to reset the tab's options to their defaults.
    ask_reset: bool,
    /// Choosing a value of the row from its list (Enter opened it): the
    /// value the cursor is on.
    pub(super) choosing: Option<usize>,
    /// The last input came from a pad: its buttons are shown at the foot.
    pub(super) pad: bool,
}

/// A row of a tab: an option (an index into the state's) or the menu's style.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Item {
    Opt(usize),
    Style,
    Console,
    See,
    /// The size of the new look's text.
    Text,
    /// NVIDIA's shader heap.
    Heap,
    /// One of `super::extra::STARTS`.
    Start(usize),
    /// Writes every F10 setting to a shareable `.ini` (`super::share`).
    Export,
    /// Reads such a file, chosen in a dialog, and applies it.
    Import,
    /// Starts the game again (two presses).
    Restart,
    /// Keyboard driving (takes effect after a restart).
    KeyboardDriving,
}

struct Section {
    title: &'static str,
    items: Vec<Item>,
}

struct Tab {
    name: &'static str,
    sections: Vec<Section>,
}

/// The tested options' places: tab, then its sections and their keys. A
/// key that is not an option is passed over; `*style` is the menu's style.
pub(super) const LAYOUT: &[(&str, &[(&str, &[&str])])] = &[
    (
        "look.tab.display",
        &[
            (
                "look.section.output",
                &["+profile", "+allow_gate_violations", "+output", "+display_mode", "resolution", "frame_rate", "vsync", "sync_interval"],
            ),
            ("look.section.image", &["gamma", "exposure"]),
            ("look.section.hdr", &["hdr", "hdr_paper_white", "hdr_peak_nits"]),
            ("look.section.effects", &["vignette", "film_grain", "lens_flares"]),
            ("look.section.fov", &["fov_third_on_foot", "fov_third_vehicle", "fov_first_on_foot", "fov_first_vehicle"]),
            ("look.section.language", &["language"]),
            ("look.section.weather", &["weather_fix"]),
            ("look.section.output", &["+stretch"]),
            ("look.section.menu", &["*style", "*see", "*text", "*export", "*import", "*restart"]),
        ],
    ),
    (
        "look.tab.controls",
        &[
            ("look.section.mouse", &["+sensitivity", "+invert_y", "+wheel_invert"]),
            ("look.section.camera", &["first_person", "+vehicle_auto_center"]),
            ("look.section.vehicle", &["*keyboard_driving"]),
            ("look.section.pad", &["+controls", "+prompts", "+ds_triggers", "+ds_trigger_strength", "+ds_lightbar", "+ds_haptics", "+haptics_gain"]),
        ],
    ),
    (
        "look.tab.hud",
        &[
            ("look.section.indicators", &["+advisor"]),
            (
                "look.section.panels",
                &["+perf_overlay", "+overlay_style", "+panel_corner", "+panel_scale", "+panel_opacity", "+panel_color"],
            ),
            ("look.section.panel_small", &["+panel_small_detail"]),
        ],
    ),
    (
        "look.tab.memory",
        &[("look.section.memory", &["+stream_budget", "+card_budget", "*heap", "nvapi_cvv"])],
    ),
    (
        "look.tab.upscaling",
        &[
            ("look.section.upscaler", &["upscaler", "scaling_mode", "upscaler_mode", "dlss_rr", "title_denoisers", "upscaler_sharpening"]),
            ("look.section.detail", &["taa", "texture_detail", "+graphics_preset"]),
        ],
    ),
    (
        "look.tab.frames",
        &[
            ("look.section.generation", &["frame_generation", "frame_generator", "+fg_backend"]),
            ("look.section.compat", &["+mfg_unlocker"]),
            ("look.section.latency", &["reflex", "reflex_warp", "antilag2"]),
            ("look.section.blur", &["motion_blur", "motion_blur_limit", "motion_blur_scale"]),
        ],
    ),
];

/// The 5-section navigation of the centered card (`new` and `modern` share this exact model).
pub(super) const NAV_LAYOUT: &[(&str, &[(&str, &[&str])])] = &[
    (
        "look.nav.profiles",
        &[
            ("look.section.profile", &["+profile", "+allow_gate_violations"]),
            ("look.section.menu_style", &["*style"]),
        ],
    ),
    (
        "look.nav.display",
        &[
            ("look.section.output", &["+output", "+display_mode", "resolution", "frame_rate", "vsync", "sync_interval"]),
            (
                "look.section.panels",
                &["+perf_overlay", "+overlay_style", "+panel_corner", "+panel_scale", "+panel_opacity", "+panel_color"],
            ),
            ("look.section.panel_small", &["+panel_small_detail"]),
            ("look.section.image", &["gamma", "exposure"]),
            ("look.section.hdr", &["hdr", "hdr_paper_white", "hdr_peak_nits"]),
            ("look.section.effects", &["vignette", "film_grain", "lens_flares"]),
            ("look.section.fov", &["fov_third_on_foot", "fov_third_vehicle", "fov_first_on_foot", "fov_first_vehicle"]),
            ("look.section.language", &["language"]),
            ("look.section.output", &["+stretch"]),
        ],
    ),
    (
        "look.nav.controls",
        &[
            ("look.section.mouse", &["+sensitivity", "+invert_y", "+wheel_invert"]),
            ("look.section.camera", &["first_person", "+vehicle_auto_center"]),
            ("look.section.vehicle", &["*keyboard_driving"]),
            ("look.section.pad", &["+controls", "+prompts", "+ds_triggers", "+ds_trigger_strength", "+ds_lightbar", "+ds_haptics", "+haptics_gain"]),
        ],
    ),
    (
        "look.nav.diagnostics",
        &[
            ("look.section.indicators", &["+advisor"]),
            ("look.section.memory", &["+stream_budget", "+card_budget", "*heap", "nvapi_cvv"]),
            ("look.section.latency", &["reflex", "reflex_warp", "antilag2"]),
            ("look.section.weather", &["weather_fix"]),
            ("look.section.menu", &["*see", "*text", "*export", "*import", "*restart"]),
        ],
    ),
    (
        "look.nav.advanced",
        &[
            ("look.section.upscaler", &["upscaler", "scaling_mode", "upscaler_mode", "dlss_rr", "title_denoisers", "upscaler_sharpening"]),
            ("look.section.detail", &["taa", "texture_detail", "+graphics_preset"]),
            ("look.section.generation", &["frame_generation", "frame_generator", "+fg_backend"]),
            ("look.section.compat", &["+mfg_unlocker"]),
            ("look.section.blur", &["motion_blur", "motion_blur_limit", "motion_blur_scale"]),
        ],
    ),
];

/// The untested options' tabs, by their keys.
pub(super) const UNTESTED_TABS: [&str; 4] = ["look.tab.quality", "look.tab.shadows", "look.tab.textures", "look.tab.water"];

pub(super) fn untested_tab(key: &str) -> usize {
    if key.contains("shadow") || key.starts_with("rt_") {
        1
    } else if key.starts_with("water") || key.starts_with("volumetrics") {
        3
    } else if key.starts_with("tex_")
        || key.contains("lod")
        || key.contains("texture")
        || key.contains("mip")
        || key.contains("cull")
        || key.contains("decoration")
        || key == "object_detail_distance"
    {
        2
    } else {
        0
    }
}

/// The tabs with the options there are, every option in one of them.
fn tabs(s: &State) -> Vec<Tab> {
    let find = |key: &str| s.opts.iter().position(|o| o.def.key == key);
    let mut placed = vec![false; s.opts.len()];
    let mut tabs: Vec<Tab> = NAV_LAYOUT
        .iter()
        .map(|(name, sections)| Tab {
            name,
            sections: sections
                .iter()
                .map(|(title, keys)| Section {
                    title,
                    items: keys
                        .iter()
                        .filter_map(|&k| {
                            if k == "*style" {
                                return Some(Item::Style);
                            }
                            if k == "*see" {
                                return Some(Item::See);
                            }
                            if k == "*text" {
                                return Some(Item::Text);
                            }
                            if k == "*heap" {
                                return Some(Item::Heap);
                            }
                            if k == "*restart" {
                                return Some(Item::Restart);
                            }
                            if k == "*export" {
                                return Some(Item::Export);
                            }
                            if k == "*import" {
                                return Some(Item::Import);
                            }
                            if k == "*keyboard_driving" {
                                return Some(Item::KeyboardDriving);
                            }
                            if let Some(key) = k.strip_prefix('+') {
                                return super::extra::start(key).map(Item::Start);
                            }
                            if k == "*console" {
                                return super::extra::start("profile").map(Item::Start);
                            }
                            let o = find(k).filter(|&o| s.opts[o].def.page == Page::Picture)?;
                            placed[o] = true;
                            Some(Item::Opt(o))
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    // Tested options this layout does not name: under "Other" in the first tab.
    let other: Vec<Item> = (0..s.opts.len())
        .filter(|&o| !placed[o] && s.opts[o].def.page == Page::Picture)
        .map(Item::Opt)
        .collect();
    tabs[0].sections.push(Section { title: "look.section.other", items: other });
    let mut untested: Vec<Vec<Item>> = vec![Vec::new(); UNTESTED_TABS.len()];
    for (o, opt) in s.opts.iter().enumerate() {
        if opt.def.page == Page::Untested {
            untested[untested_tab(opt.def.key)].push(Item::Opt(o));
        }
    }
    // Untested title options live under Advanced as their own named sections (5 nav sections
    // total instead of a slanted 10-tab strip).
    for (name, items) in UNTESTED_TABS.iter().zip(untested) {
        if !items.is_empty() {
            tabs[4].sections.push(Section { title: name, items });
        }
    }
    for t in &mut tabs {
        t.sections.retain(|s| !s.items.is_empty());
    }
    tabs.retain(|t| !t.sections.is_empty());
    tabs
}

fn rows(tab: &Tab) -> Vec<Item> {
    tab.sections.iter().flat_map(|s| s.items.iter().copied()).collect()
}

fn t(key: &str) -> &str {
    mothercore_core::i18n::text(key)
}

/// The new look's share of a press: `act`, the actions pressed or repeating.
/// How many values a row has and the index of the one it has, in the order
/// the help lists them; none for a row whose value is not chosen here.
fn values_of(s: &State, item: &Item) -> Option<(usize, usize)> {
    match *item {
        Item::Opt(o) if s.opts[o].env.is_none() => Some((s.opts[o].def.choices.len() + 1, menu::index(s.opts[o].wanted))),
        Item::Style => Some((STYLE_NAMES.len(), style_index(s))),
        Item::Text => Some((TEXTS.len(), TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0))),
        Item::Heap => {
            let now = super::extra::asked().or(super::extra::heap().flatten());
            Some((super::extra::HEAPS.len(), super::extra::HEAPS.iter().position(|&mb| Some(mb) == now).unwrap_or(0)))
        }
        Item::Start(i) if !super::extra::fixed(i) => Some((super::extra::STARTS[i].values.len(), super::extra::current(s, i))),
        Item::See => Some((menu::SEES.len(), menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(0))),
        Item::Console if !menu::console_fixed() => Some((2, usize::from(menu::series_s(s)))),
        Item::KeyboardDriving => Some((2, usize::from(mouse::keyboard_driving_wanted()))),
        _ => None,
    }
}

/// The row given its value `to`, an index as [`values_of`] counts.
fn set_to(s: &mut State, item: Item, to: usize) {
    match item {
        Item::Opt(o) => {
            if menu::index(s.opts[o].wanted) != to {
                menu::change(s, o, menu::pick(to));
            }
        }
        Item::Style => {
            if to != style_index(s) {
                menu::set_style(s, STYLE_NAMES[to.min(STYLE_NAMES.len() - 1)]);
            }
        }
        Item::Text => menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0)),
        Item::Heap => {
            let mb = super::extra::HEAPS[to];
            let now = super::extra::asked().or(super::extra::heap().flatten());
            if Some(mb) != now && !super::extra::set_heap(mb) {
                s.menu.note = Some(t("look.heap.refused").to_owned());
            }
        }
        Item::Start(i) => {
            if !super::extra::selection(s, i).selected(to) {
                super::extra::set(s, i, to);
            }
        }
        Item::See => menu::set_see(s, menu::SEES[to]),
        Item::Console => {
            if (to == 1) != menu::series_s(s) {
                menu::switch_console(s);
            }
        }
        Item::KeyboardDriving => menu::set_keyboard_driving(s, to != 0),
        Item::Restart | Item::Export | Item::Import => {}
    }
}

/// The new look's share of a press: `act`, the actions pressed or repeating.
pub(super) fn act_on(s: &mut State, act: u32) {
    let tabs = tabs(s);
    let n = tabs.len();
    s.menu.look.row.resize(n, 0);
    s.menu.look.tab = s.menu.look.tab.min(n - 1);
    let tab = s.menu.look.tab;
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row[tab].min(list.len().saturating_sub(1));
    let armed = s.menu.note.as_deref() == Some(t("look.restart.again"));
    s.menu.note = None;
    // Reset the tab? Yes or no, nothing else.
    if s.menu.look.ask_reset {
        if act & CONFIRM != 0 {
            for item in &list {
                if let Item::Opt(o) = *item
                    && s.opts[o].env.is_none()
                {
                    menu::change(s, o, None);
                }
            }
            s.menu.look.ask_reset = false;
        } else if act & BACK != 0 {
            s.menu.look.ask_reset = false;
        }
        return;
    }
    // Choosing from the row's list: up and down move, Enter takes, back leaves.
    if let Some(k) = s.menu.look.choosing {
        let Some((n, _)) = list.get(at).and_then(|i| values_of(s, i)) else {
            s.menu.look.choosing = None;
            return;
        };
        if act & UP != 0 {
            s.menu.look.choosing = Some((k + n - 1) % n);
        } else if act & DOWN != 0 {
            s.menu.look.choosing = Some((k + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.look.choosing = None;
            set_to(s, list[at], k);
        } else if act & BACK != 0 {
            s.menu.look.choosing = None;
        }
        return;
    }
    if act & UP != 0 {
        s.menu.look.row[tab] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.look.row[tab] = (at + 1) % list.len();
    } else if act & PREV_PAGE != 0 {
        s.menu.look.tab = (tab + n - 1) % n;
    } else if act & NEXT_PAGE != 0 {
        s.menu.look.tab = (tab + 1) % n;
    } else if act & RESET_ALL != 0 {
        s.menu.look.ask_reset = true;
    } else if act & CONFIRM != 0
        && let Some((n, now)) = list.get(at).and_then(|i| values_of(s, i))
        && n > 2
    {
        s.menu.look.choosing = Some(now);
    } else if act & (LEFT | RIGHT | CONFIRM | RESET) != 0 {
        let back = act & LEFT != 0;
        match list.get(at) {
            Some(Item::Export) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::export(s));
                }
            }
            Some(Item::Import) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::start_import(s));
                }
            }
            Some(Item::Restart) => {
                if act & CONFIRM != 0 {
                    if !armed {
                        s.menu.note = Some(t("look.restart.again").to_owned());
                    } else if !super::extra::restart() {
                        s.menu.note = Some(t("look.restart.failed").to_owned());
                    }
                }
            }
            Some(Item::Style) => {
                let now = style_index(s);
                let n = STYLE_NAMES.len();
                let to = if act & RESET != 0 {
                    style_index_for("new")
                } else if back {
                    (now + n - 1) % n
                } else {
                    (now + 1) % n
                };
                if to != now {
                    menu::set_style(s, STYLE_NAMES[to]);
                }
            }
            Some(Item::Text) => {
                let now = TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0);
                let n = TEXTS.len();
                let to = if act & RESET != 0 { 0 } else if back { (now + n - 1) % n } else { (now + 1) % n };
                menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0));
            }
            Some(Item::Heap) => {
                if act & RESET == 0 {
                    let now = super::extra::asked().or(super::extra::heap().flatten());
                    let to = match now {
                        Some(1024) if !back => 2048,
                        Some(2048) if back => 1024,
                        Some(mb @ (1024 | 2048)) => mb,
                        _ => if back { 2048 } else { 1024 },
                    };
                    if Some(to) != now && !super::extra::set_heap(to) {
                        s.menu.note = Some(t("look.heap.refused").to_owned());
                    }
                }
            }
            Some(&Item::Start(i))
                if super::extra::STARTS[i].key == "allow_gate_violations"
                    && super::extra::selected_profile(s) != "performance" =>
            {
                s.menu.note = Some(t("look.start.allow_gate_violations.restricted").to_owned());
            }
            Some(&Item::Start(i)) if super::extra::STARTS[i].key == "graphics_preset" => {
                if act & CONFIRM != 0 {
                    super::extra::toggle_performance_preset(s);
                } else if act & RIGHT != 0 {
                    super::extra::apply_performance_preset(s);
                } else if act & (RESET | LEFT) != 0 {
                    super::extra::restore_performance_preset(s);
                }
            }
            Some(&Item::Start(i)) if super::extra::fixed(i) => {
                s.menu.note = Some(t("look.start.fixed").to_owned());
            }
            Some(&Item::Start(i)) => {
                let n = super::extra::STARTS[i].values.len();
                let now = super::extra::current(s, i);
                let to = if act & RESET != 0 { 0 } else if back { (now + n - 1) % n } else { (now + 1) % n };
                super::extra::set(s, i, to);
            }
            Some(Item::See) => {
                let now = menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(2);
                let count = menu::SEES.len();
                let to = if act & RESET != 0 {
                    menu::SEE_DEFAULT
                } else {
                    menu::SEES[if back { (now + count - 1) % count } else { (now + 1) % count }]
                };
                menu::set_see(s, to);
            }
            Some(Item::Console) if menu::console_fixed() => {
                s.menu.note = Some(t("look.console.cli").to_owned());
            }
            Some(Item::Console) => {
                if act & RESET == 0 || menu::series_s(s) {
                    menu::switch_console(s);
                }
            }
            Some(Item::KeyboardDriving) => {
                let now = usize::from(mouse::keyboard_driving_wanted());
                let to = if act & RESET != 0 { 0 } else { 1 - now };
                if to != now {
                    menu::set_keyboard_driving(s, to != 0);
                }
            }
            Some(&Item::Opt(o)) => match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
                Some(var) => s.menu.note = Some(mothercore_core::i18n::format("menu.note.fixed_by_env", &[&var])),
                None if act & RESET != 0 => menu::change(s, o, None),
                None => {
                    let count = s.opts[o].def.choices.len() + 1;
                    let now = menu::index(s.opts[o].wanted);
                    let next = if back { (now + count - 1) % count } else { (now + 1) % count };
                    menu::change(s, o, menu::pick(next));
                }
            },
            None => {}
        }
    } else if act & BACK != 0 {
        menu::close(s);
    }
}

/// A row's control at the right of the list.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
    /// Off or on, as a switch.
    Switch(bool),
    /// One of a list: the value, its place ("2 / 5") and both arrows.
    Choice,
}

/// A line of the list as it is laid out.
#[derive(Clone)]
enum Line {
    Heading(String),
    Row { label: String, value: String, values: Vec<String>, control: Control, dim: bool, pending: bool },
}

const LIST_TOP: f32 = 72.0;
const LIST_BOTTOM: f32 = 824.0;
const ROW_H: f32 = 36.0;
const HEAD_H: f32 = 22.0;

#[derive(Clone)]
struct ListLayout {
    bounds: Vec<(f32, f32)>,
    scroll: f32,
}

impl ListLayout {
    fn new(lines: &[Line], picked: usize, previous: f32) -> Self {
        let mut y = LIST_TOP;
        let mut bounds = Vec::with_capacity(lines.len());
        for (i, line) in lines.iter().enumerate() {
            if i > 0 && matches!(line, Line::Heading(_)) {
                y += HEAD_H;
            }
            bounds.push((y, y + ROW_H));
            y += ROW_H;
        }
        let mut scroll = previous.clamp(0.0, (y - LIST_BOTTOM).max(0.0));
        if let Some(&(start, end)) = bounds.get(picked) {
            // Keep a section heading with its first row when scrolling back up.
            let start = if picked > 0 && matches!(lines[picked - 1], Line::Heading(_)) {
                bounds[picked - 1].0
            } else {
                start
            };
            scroll = scroll.clamp(end - LIST_BOTTOM, start - LIST_TOP);
        }
        Self { bounds, scroll }
    }
}

/// What the picture shows, read from the state under its lock, so that the
/// painting (at the present) needs nothing of it.
fn style_index(s: &State) -> usize {
    style_index_for(menu::style(s))
}

fn style_index_for(name: &str) -> usize {
    STYLE_NAMES.iter().position(|&n| n == name).unwrap_or(1)
}

const STYLE_NAMES: [&str; 3] = ["classic", "new", "modern"];

#[derive(Clone)]
struct View {
    chinese: bool,
    title: String,
    playtime: Option<String>,
    badge_profile: String,
    badge_gate: String,
    badge_gate_ok: bool,
    badge_overlay: String,
    badge_style: String,
    /// Queued next-start profile/gate change, shown as a separate header badge.
    badge_next: Option<String>,
    tabs: Vec<String>,
    tab: usize,
    lines: Vec<Line>,
    layout: ListLayout,
    picked: usize,
    help_title: String,
    help_text: String,
    options: Vec<(String, bool)>,
    /// The option the cursor is on while a value is chosen from the list.
    pub(super) choosing: Option<usize>,
    notes: Vec<String>,
    foot_note: Option<String>,
    pad: bool,
    ask_reset: bool,
    see: u8,
    /// The text's own scale (letters and button prompts, not the layout).
    text: f32,
    words: Words,
}

/// The look's own words in the language shown.
#[derive(Clone)]
struct Words {
    options: String,
    buttons: [(String, char); 5],
    reset_title: String,
    reset_text: String,
    yes: String,
    no: String,
}

fn upper(text: &str, chinese: bool) -> String {
    if chinese { text.to_owned() } else { text.to_uppercase() }
}

/// The sizes of the new look's text: kept value, message key, scale (as Darner's).
const TEXTS: [(&str, &str, f32); 4] =
    [("small", "look.text.small", 1.0), ("medium", "look.text.medium", 1.12), ("large", "look.text.large", 1.25), ("xlarge", "look.text.xlarge", 1.4)];

fn text_size(s: &State) -> (&'static str, &'static str, f32) {
    let kept = menu::value(s, "text");
    TEXTS.iter().copied().find(|t| Some(t.0) == kept.as_deref()).unwrap_or(TEXTS[0])
}

/// The text size kept in the menu's file, by its name (`small` when none).
pub(super) fn text_name(s: &State) -> &'static str {
    text_size(s).0
}

/// The names of the text sizes, the default first.
pub(super) fn text_names() -> Vec<&'static str> {
    TEXTS.iter().map(|t| t.0).collect()
}

fn heap_name(mb: Option<u32>) -> String {
    match mb {
        Some(mb) => format!("{mb} MiB"),
        None => format!("512 MiB ({})", t("look.heap.driver_default")),
    }
}

fn console_name(series_s: bool) -> &'static str {
    if series_s { "Xbox Series S" } else { "Xbox Series X" }
}

fn profile_badge_name(id: &str) -> &'static str {
    match id {
        "series-s" => "SERIES S",
        "ps5-pro" => "PS5 PRO",
        "performance" => "PERFORMANCE",
        _ => "SERIES X",
    }
}

/// Header profile/gate badges describe the active session; a queued next-start
/// profile or gate override gets its own clearly labelled `NEXT START:` badge.
fn profile_badges(
    active: mothercore_gpu::profile::Profile,
    active_allow_gate: bool,
    selected: &str,
    selected_allow_gate: bool,
) -> (String, String, bool, Option<String>) {
    use mothercore_gpu::profile::Profile;
    let active_id = active.id();
    let active_gate = active == Profile::Performance && active_allow_gate;
    let selected_gate = selected == "performance" && selected_allow_gate;
    let badge_profile = profile_badge_name(active_id).to_owned();
    let badge_gate = if active_gate { "NON-PARITY" } else { "PARITY" }.to_owned();
    let badge_next = if selected != active_id {
        let mut next = format!("NEXT START: {}", profile_badge_name(selected));
        if selected_gate {
            next.push_str(" · NON-PARITY");
        }
        Some(next)
    } else if selected_gate != active_gate {
        Some(format!("NEXT START: {}", if selected_gate { "NON-PARITY" } else { "PARITY" }))
    } else {
        None
    };
    (badge_profile, badge_gate, !active_gate, badge_next)
}

fn view(s: &mut State) -> View {
    let chinese = mothercore_core::i18n::language().starts_with("zh");
    let tabs = tabs(s);
    let tab = s.menu.look.tab.min(tabs.len() - 1);
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row.get(tab).copied().unwrap_or(0).min(list.len().saturating_sub(1));
    let style_words = [
        t("look.menu_style.classic").to_owned(),
        t("look.menu_style.new").to_owned(),
        t("look.menu_style.modern").to_owned(),
    ];
    let console_words = [console_name(false).to_owned(), console_name(true).to_owned()];
    let selected_profile = super::extra::selected_profile(s);
    let selected_allow_gate = super::extra::start("allow_gate_violations").is_some_and(|i| {
        super::extra::STARTS[i].values[super::extra::current(s, i)].0 == "1"
    });
    let active_profile = mothercore_gpu::profile::current();
    let (badge_profile, badge_gate, badge_gate_ok, badge_next) = profile_badges(
        active_profile,
        mothercore_gpu::profile::allow_gate_violations(),
        selected_profile,
        selected_allow_gate,
    );
    let overlay_value = super::extra::start("overlay_style").map(|i| {
        super::extra::STARTS[i].values[super::extra::current(s, i)].0
    });
    let badge_overlay = match overlay_value {
        Some("steam") => "MEDIUM OVERLAY",
        Some("mini") => "SMALL OVERLAY",
        _ => "FULL OVERLAY",
    }
    .to_owned();
    let badge_style = match menu::style(s) {
        "classic" => "CLASSIC",
        "modern" => "MODERN RUST",
        _ => "NEW",
    }
    .to_owned();
    let mut lines = Vec::new();
    let mut picked = 0;
    let mut n = 0;
    let mut pending_any = false;
    for section in &tabs[tab].sections {
        lines.push(Line::Heading(upper(t(section.title), chinese)));
        for item in &section.items {
            if n == at {
                picked = lines.len();
            }
            n += 1;
            lines.push(match *item {
                Item::Style => Line::Row {
                    label: t("look.menu_style.label").to_owned(),
                    value: style_words[style_index(s)].clone(),
                    values: style_words.to_vec(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Export => Line::Row {
                    label: t("look.share.export.label").to_owned(),
                    value: t("look.share.export.value").to_owned(),
                    values: vec![t("look.share.export.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Import => Line::Row {
                    label: t("look.share.import.label").to_owned(),
                    value: t("look.share.import.value").to_owned(),
                    values: vec![t("look.share.import.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Restart => Line::Row {
                    label: t("look.restart.label").to_owned(),
                    value: t("look.restart.value").to_owned(),
                    values: vec![t("look.restart.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::KeyboardDriving => {
                    let on = mouse::keyboard_driving_wanted();
                    let pending = on != crate::vehicle::keyboard_driving();
                    pending_any |= pending;
                    Line::Row {
                        label: t("controls.keyboard_driving.label").to_owned(),
                        value: t(if on { "menu.choice.on" } else { "menu.choice.off" }).to_owned(),
                        values: vec![t("menu.choice.off").to_owned(), t("menu.choice.on").to_owned()],
                        control: Control::Switch(on),
                        dim: false,
                        pending,
                    }
                }
                Item::Text => Line::Row {
                    label: t("look.text.label").to_owned(),
                    value: t(text_size(s).1).to_owned(),
                    values: TEXTS.iter().map(|x| t(x.1).to_owned()).collect(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Heap => {
                    let read = super::extra::heap();
                    let pending = super::extra::asked().is_some_and(|a| Some(Some(a)) != read);
                    pending_any |= pending;
                    let shown = super::extra::asked().map(Some).or(read);
                    Line::Row {
                        label: t("look.heap.label").to_owned(),
                        value: shown.map_or_else(|| t("look.heap.unknown").to_owned(), heap_name),
                        values: super::extra::HEAPS.iter().map(|&mb| heap_name(Some(mb))).collect(),
                        control: Control::Choice,
                        dim: read.is_none(),
                        pending,
                    }
                }
                Item::Start(i) => {
                    let o = &super::extra::STARTS[i];
                    let at = super::extra::selection(s, i);
                    let fixed = super::extra::fixed(i)
                        || (o.key == "allow_gate_violations" && selected_profile != "performance");
                    let pending = if o.key == "profile" {
                        o.values[at.index].0 != active_profile.id()
                    } else if o.key == "allow_gate_violations" {
                        let chosen = o.values[at.index].0 == "1" && selected_profile == "performance";
                        chosen != (active_profile == mothercore_gpu::profile::Profile::Performance
                            && mothercore_gpu::profile::allow_gate_violations())
                    } else {
                        false
                    };
                    pending_any |= pending;
                    let values: Vec<String> = o.values.iter().map(|v| super::extra::name(v.1).to_owned()).collect();
                    let off_on = o.values.len() == 2 && o.values.iter().all(|v| v.1.starts_with("menu.choice.o"));
                    Line::Row {
                        label: t(&format!("look.start.{}.label", o.key)).to_owned(),
                        value: at.custom.map_or_else(|| values[at.index].clone(), |sens| sens.to_string()),
                        control: if off_on { Control::Switch(o.values[at.index].0 == "1") } else { Control::Choice },
                        values,
                        dim: fixed,
                        pending,
                    }
                }
                Item::See => Line::Row {
                    label: t("look.see.label").to_owned(),
                    value: format!("{} %", menu::see(s)),
                    values: menu::SEES.iter().map(|v| format!("{v} %")).collect(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Console => {
                    let chosen = menu::series_s(s);
                    let running = crate::console::current() == crate::console::Console::SeriesS;
                    let pending = !menu::console_fixed() && chosen != running;
                    pending_any |= pending;
                    Line::Row {
                        label: t("look.console.label").to_owned(),
                        value: console_words[usize::from(chosen)].clone(),
                        values: console_words.to_vec(),
                        control: Control::Choice,
                        dim: menu::console_fixed(),
                        pending,
                    }
                }
                Item::Opt(o) => {
                    let opt = &s.opts[o];
                    let label = menu::setting_label(opt.def).to_owned();
                    match &opt.env {
                        Some((text, _)) => Line::Row {
                            label,
                            value: text.clone(),
                            values: vec![text.clone()],
                            control: Control::Choice,
                            dim: true,
                            pending: false,
                        },
                        None => {
                            let values: Vec<String> = std::iter::once(opt.display_text(None))
                                .chain((0..opt.def.choices.len()).map(|i| opt.display_text(Some(i))))
                                .collect();
                            let texts: Vec<&str> = opt.def.choices.iter().map(|c| c.text).collect();
                            let control = match opt.wanted {
                                Some(i) if texts == ["off", "on"] => Control::Switch(i == 1),
                                _ => Control::Choice,
                            };
                            let pending = opt.wanted != opt.running && matches!(opt.when(s.live), When::Start(_));
                            pending_any |= pending;
                            let values: Vec<String> = values.into_iter().enumerate().map(|(j, v)| with_size(s, opt, j.checked_sub(1), v)).collect();
                            let value = with_size(s, opt, opt.wanted, opt.display_text(opt.wanted));
                            Line::Row { label, value, values, control, dim: unused(s, opt), pending }
                        }
                    }
                }
            });
        }
    }
    let (help_title, help_text, options, mut notes) = match list.get(at) {
        Some(Item::Style) => (
            t("look.menu_style.label").to_owned(),
            t("look.menu_style.about").to_owned(),
            style_words
                .iter()
                .enumerate()
                .map(|(i, w)| (w.clone(), i == style_index(s)))
                .collect(),
            Vec::new(),
        ),
        Some(Item::Export) => (
            t("look.share.export.label").to_owned(),
            mothercore_core::i18n::format("look.share.export.about", &[&super::share::FILE_NAME]),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Import) => (
            t("look.share.import.label").to_owned(),
            t("look.share.import.about").to_owned(),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Restart) => (
            t("look.restart.label").to_owned(),
            t("look.restart.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::KeyboardDriving) => (
            t("controls.keyboard_driving.label").to_owned(),
            t("controls.about.keyboard_driving").to_owned(),
            vec![
                (t("menu.choice.off").to_owned(), !mouse::keyboard_driving_wanted()),
                (t("menu.choice.on").to_owned(), mouse::keyboard_driving_wanted()),
            ],
            Vec::new(),
        ),
        Some(Item::Text) => (
            t("look.text.label").to_owned(),
            t("look.text.about").to_owned(),
            TEXTS.iter().map(|x| (t(x.1).to_owned(), x.0 == text_size(s).0)).collect(),
            Vec::new(),
        ),
        Some(Item::Heap) => {
            let read = super::extra::heap();
            let mut notes = vec![t("look.heap.admin").to_owned()];
            if read.is_none() {
                notes.push(t("look.heap.unknown").to_owned());
            }
            if let Some(a) = super::extra::asked() {
                notes.push(format!("\t{}", mothercore_core::i18n::format("look.heap.asked", &[&heap_name(Some(a))])));
            }
            (
                t("look.heap.label").to_owned(),
                t("look.heap.about").to_owned(),
                super::extra::HEAPS.iter().map(|&mb| (heap_name(Some(mb)), read == Some(Some(mb)))).collect(),
                notes,
            )
        }
        Some(&Item::Start(i)) => {
            let o = &super::extra::STARTS[i];
            let at = super::extra::selection(s, i);
            let mut notes = if super::extra::live_now(o) {
                Vec::new()
            } else {
                vec![t("look.console.next").to_owned()]
            };
            if super::extra::fixed(i) {
                notes.push(mothercore_core::i18n::format("look.start.fixed_by", &[&o.first.unwrap_or("")]));
            }
            if o.key == "allow_gate_violations" {
                if super::extra::selected_profile(s) != "performance" {
                    notes.push(t("look.start.allow_gate_violations.restricted").to_owned());
                } else if at.selected(o.values.iter().position(|v| v.0 == "1").unwrap_or(0)) {
                    notes.push(t("look.start.allow_gate_violations.warning").to_owned());
                }
            }
            (
                t(&format!("look.start.{}.label", o.key)).to_owned(),
                t(&format!("look.start.{}.about", o.key)).to_owned(),
                o.values.iter().enumerate().map(|(j, v)| (super::extra::name(v.1).to_owned(), at.selected(j))).collect(),
                notes,
            )
        }
        Some(Item::See) => (
            t("look.see.label").to_owned(),
            t("look.see.about").to_owned(),
            menu::SEES.iter().map(|&v| (format!("{v} %"), v == menu::see(s))).collect(),
            Vec::new(),
        ),
        Some(Item::Console) => {
            let chosen = menu::series_s(s);
            let running = crate::console::current() == crate::console::Console::SeriesS;
            let mut notes = vec![t("look.console.next").to_owned()];
            if menu::console_fixed() {
                notes.push(t("look.console.cli").to_owned());
            }
            notes.push(format!("\t{}", mothercore_core::i18n::format("menu.status.this_run", &[&console_name(running)])));
            (
                t("look.console.label").to_owned(),
                t("look.console.about").to_owned(),
                vec![(console_words[0].clone(), !chosen), (console_words[1].clone(), chosen)],
                notes,
            )
        }
        Some(&Item::Opt(o)) => {
            let opt = &s.opts[o];
            // The default named for whose it is: the game's or the layer's.
            let layer = opt.def.target.layer_default().is_some();
            let short = mothercore_core::i18n::text(if layer { "menu.value.default" } else { "menu.value.title" });
            let shown = opt.display_text(None);
            let whose = t(if layer { "look.default.layer_name" } else { "look.default.title_name" });
            // "Default (Mothercore): DLSS ...", the value known after a colon.
            let detail = shown.strip_prefix(short).map(str::trim).and_then(|d| d.strip_prefix('(')).and_then(|d| d.strip_suffix(')'));
            let default_text = match detail {
                Some(d) if !d.is_empty() => format!("{whose}: {d}"),
                _ => whose.to_owned(),
            };
            let mut options = vec![(with_size(s, opt, None, default_text), opt.wanted.is_none())];
            options.extend((0..opt.def.choices.len()).map(|i| (with_size(s, opt, Some(i), opt.display_text(Some(i))), opt.wanted == Some(i))));
            let mut notes = Vec::new();
            if matches!(opt.def.key, "scaling_mode" | "upscaler_mode") {
                let (w, h) = output_size(s);
                notes.push(mothercore_core::i18n::format("look.res.output", &[&format!("{w} × {h}")]));
                if unused(s, opt) {
                    notes.push(t(if opt.def.key == "scaling_mode" { "look.res.unused_upscaler" } else { "look.res.needs_upscaler" }).to_owned());
                }
            }
            match (&opt.env, opt.def.env) {
                (Some((text, _)), Some(var)) => notes.push(mothercore_core::i18n::format("menu.effect.env", &[&var, text])),
                _ => {
                    let when = opt.when(s.live);
                    let soon = matches!(when, When::Now | When::Reset);
                    let running = if opt.wanted != opt.running && !soon {
                        mothercore_core::i18n::format("menu.status.this_run", &[&opt.display_text(opt.running)])
                    } else {
                        super::ours_status(opt.def.target)
                    };
                    // A line after a tab: plain help under the pink note, in white.
                    notes.push(format!("{}\t{running}", super::file::when_localized(when)));
                }
            }
            if opt.env.is_none() {
                // What the first value, the default, is.
                let key = if opt.def.target.layer_default().is_some() { "look.default.layer" } else { "look.default.title" };
                notes.push(format!("	{}", t(key)));
            }
            if s.manager.is_none() && opt.def.target.in_block() {
                notes.push(t("menu.status.no_hooks").to_owned());
            }
            (menu::setting_label(opt.def).to_owned(), menu::setting_about(opt.def).to_owned(), options, notes)
        }
        None => (String::new(), String::new(), Vec::new(), Vec::new()),
    };
    if tabs[tab].sections.iter().any(|s| s.title == "look.section.untested") {
        notes.push(format!("\t{}", t("menu.page_about.untested")));
    }
    let foot_note = match &s.menu.note {
        Some(note) => Some(note.clone()),
        None if pending_any => Some(t("look.pending_restart").to_owned()),
        None => None,
    };
    s.menu.look.scroll.resize(tabs.len(), 0.0);
    let layout = ListLayout::new(&lines, picked, s.menu.look.scroll[tab]);
    s.menu.look.scroll[tab] = layout.scroll;
    View {
        chinese,
        title: t("look.title").to_owned(),
        playtime: menu::playtime_line(s),
        badge_profile,
        badge_gate,
        badge_gate_ok,
        badge_overlay,
        badge_style,
        badge_next,
        tabs: tabs.iter().map(|t_| upper(t(t_.name), chinese)).collect(),
        tab,
        lines,
        layout,
        picked,
        help_title: upper(&help_title, chinese),
        help_text,
        options,
        choosing: s.menu.look.choosing,
        notes,
        foot_note,
        pad: s.menu.look.pad,
        ask_reset: s.menu.look.ask_reset,
        see: menu::see(s),
        text: text_size(s).2,
        words: Words {
            options: t("look.options").to_owned(),
            buttons: [
                (upper(t("look.foot.reset_all"), chinese), 'Y'),
                (upper(t("look.foot.reset_default"), chinese), 'X'),
                (upper(t("look.foot.switch_tab"), chinese), 'T'),
                (upper(t("look.foot.select"), chinese), 'A'),
                (upper(t("look.foot.back"), chinese), 'B'),
            ],
            reset_title: upper(t("look.reset.title"), chinese),
            reset_text: t("look.reset.text").to_owned(),
            yes: upper(t("look.reset.yes"), chinese),
            no: upper(t("look.reset.no"), chinese),
        },
    }
}

fn opt_of<'a>(s: &'a State, key: &str) -> Option<&'a super::Opt> {
    s.opts.iter().find(|o| o.def.key == key)
}

/// The value an option has in the file (the environment's first), if any.
fn value_of(opt: &super::Opt) -> Option<f64> {
    match &opt.env {
        Some((_, v)) => Some(*v),
        None => opt.wanted.map(|i| opt.def.choices[i].value),
    }
}

/// The output size chosen (at the next start), else the console's default.
fn output_size(s: &State) -> (u32, u32) {
    match opt_of(s, "resolution").and_then(value_of) {
        Some(v) => mothercore_game::settings::size_of(v),
        None if crate::console::current() == crate::console::Console::SeriesS => (1920, 1080),
        None => (3840, 2160),
    }
}

/// Whether DLSS or FSR upscales (the default is the layer's DLSS or FSR).
fn upscaler_on(s: &State) -> bool {
    opt_of(s, "upscaler").and_then(value_of).is_none_or(|v| v != 0.0)
}

/// Whether the option does nothing as the others stand.
fn unused(s: &State, opt: &super::Opt) -> bool {
    match opt.def.key {
        "scaling_mode" => upscaler_on(s),
        "upscaler_mode" => !upscaler_on(s),
        _ => false,
    }
}

/// Suffix naming the internal render resolution and its share of the output.
fn render_size_suffix(w: u32, h: u32, a: u32, b: u32, ratio: f64) -> String {
    let pct = ratio * 100.0;
    let shown = if (pct - pct.round()).abs() < 0.05 { format!("{pct:.0}%") } else { format!("{pct:.1}%") };
    format!(" · Internal render: {a} × {b} ({shown} of {w} × {h})")
}

/// The render size of a value of the render scale or of the upscaler's mode,
/// after its name. The default and choices say explicitly that this is the
/// internal render size, not the game's output size.
fn with_size(s: &State, opt: &super::Opt, pick: Option<usize>, text: String) -> String {
    let (w, h) = output_size(s);
    let size = match opt.def.key {
        "scaling_mode" => {
            let i = match pick {
                Some(i) => Some(i),
                None => opt.title.map(|v| v as usize),
            };
            i.and_then(|i| opt.def.choices.get(i)).and_then(|c| {
                let (a, b) = c.text.split_once('/')?;
                let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
                Some(((w as f64 * a / b).round() as u32, (h as f64 * a / b).round() as u32, a / b))
            })
        }
        "upscaler_mode" => {
            let r = match &opt.env {
                Some((_, v)) => *v,
                None => pick.map_or(0.5, |i| opt.def.choices[i].value),
            };
            let side = |x: u32| (((x as f64 * r) / 16.0).round() as u32 * 16).max(16);
            Some((side(w), side(h), r))
        }
        _ => None,
    };
    match size {
        Some((a, b, ratio)) => format!("{text}{}", render_size_suffix(w, h, a, b, ratio)),
        None => text,
    }
}

/// Shows the menu as it stands in the selected renderer (`classic`, `new` or
/// `modern`) from the next present on. All three paint the same `view(s)` row
/// set built from [`NAV_LAYOUT`]; False only if painting is unavailable (the
/// caller then shows the emergency text panel).
pub(super) fn show(s: &mut State, modern: bool) -> bool {
    if s.opts.is_empty() {
        return false;
    }
    let classic = super::menu::style(s) == "classic";
    let v = view(s);
    if classic {
        if paint_old(&v, 320, 180).is_none() {
            return false;
        }
        mothercore_gpu::overlay::show_painted(Arc::new(move |w, h| paint_old(&v, w, h)));
        return true;
    }
    if modern {
        mothercore_gpu::overlay::show_painted(Arc::new(move |w, h| paint_rust(&v, w, h)));
        return true;
    }
    // A first painting here, small, tells whether GDI paints at all.
    if paint_gdi(&v, 320, 180).is_none() {
        return false;
    }
    mothercore_gpu::overlay::show_painted(Arc::new(move |w, h| paint_gdi(&v, w, h)));
    true
}

// ---------------------------------------------------------------- painting

type Rgb = (u8, u8, u8);

const LOGO_64: &[u8] = include_bytes!("logo_64.rgba");

// Mothercore Cyber-Glass palette: midnight navy-slate, electric cyan, and coral accents.
const PLUM_TL: Rgb = (0x0D, 0x14, 0x1E);
const PLUM_BL: Rgb = (0x0A, 0x10, 0x18);
const PLUM_TR: Rgb = (0x14, 0x26, 0x36);
const PLUM_BR: Rgb = (0x0F, 0x19, 0x26);
const WHITE: Rgb = (0xF1, 0xF5, 0xF9);
const IVORY: Rgb = (0xE6, 0xF4, 0xF8);
const LILAC: Rgb = (0x38, 0xE8, 0xFF);
const INK: Rgb = (0x0A, 0x12, 0x1B);
const PINK: Rgb = (0xF2, 0x6C, 0x5B);
const DIM: Rgb = (0x8A, 0x9B, 0xB0);

const TITLE_FACE: &str = "Bahnschrift SemiBold Condensed";
const HEAD_FACE: &str = "Bahnschrift SemiBold Condensed";
const BODY_FACE: &str = "Verdana";
const CHINESE_FACE: &str = "Microsoft YaHei UI";

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels_per_meter: i32,
    y_pels_per_meter: i32,
    clr_used: u32,
    clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 1],
}

#[repr(C)]
struct GdiSize {
    cx: i32,
    cy: i32,
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
    fn DeleteDC(hdc: *mut c_void) -> i32;
    fn CreateDIBSection(
        hdc: *mut c_void,
        info: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: *mut c_void,
        offset: u32,
    ) -> *mut c_void;
    fn SelectObject(hdc: *mut c_void, object: *mut c_void) -> *mut c_void;
    fn DeleteObject(object: *mut c_void) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> *mut c_void;
    fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn TextOutW(hdc: *mut c_void, x: i32, y: i32, text: *const u16, count: i32) -> i32;
    fn GetTextExtentPoint32W(hdc: *mut c_void, text: *const u16, count: i32, size: *mut GdiSize) -> i32;
    fn GdiFlush() -> i32;
}

const TRANSPARENT: i32 = 1;
const ANTIALIASED_QUALITY: u32 = 4;
const DEFAULT_CHARSET: u32 = 1;

type Font = (&'static str, u32, i32);

/// A DIB section to paint on: shapes into its pixels, text with GDI as it
/// comes (GDI leaves the alpha byte of the pixels it touched at 0, which
/// [`Canvas::finish`] makes solid).
struct Canvas {
    dc: *mut c_void,
    bitmap: *mut c_void,
    old: *mut c_void,
    bits: *mut u8,
    w: i32,
    h: i32,
    fonts: HashMap<Font, *mut c_void>,
    chinese: bool,
}

impl Canvas {
    fn new(w: u32, h: u32, chinese: bool) -> Option<Canvas> {
        let info = BitmapInfo {
            header: BitmapInfoHeader {
                size: size_of::<BitmapInfoHeader>() as u32,
                width: w as i32,
                height: -(h as i32),
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                x_pels_per_meter: 0,
                y_pels_per_meter: 0,
                clr_used: 0,
                clr_important: 0,
            },
            colors: [0],
        };
        // SAFETY: a DC and a DIB section of our own, released in `drop`.
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT);
            Some(Canvas { dc, bitmap, old, bits: bits.cast(), w: w as i32, h: h as i32, fonts: HashMap::new(), chinese })
        }
    }

    fn px(&mut self) -> &mut [u8] {
        // SAFETY: the DIB section's pixels, 4 bytes each, ours while the canvas lives; GDI's
        // drawing so far is finished first.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize)
        }
    }

    fn font(&mut self, (face, px, weight): Font) -> *mut c_void {
        let face = if self.chinese { CHINESE_FACE } else { face };
        *self.fonts.entry((face, px, weight)).or_insert_with(|| {
            let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
            // SAFETY: a font of our own, deleted in `drop`.
            unsafe { CreateFontW(-(px as i32), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, ANTIALIASED_QUALITY, 0, name.as_ptr()) }
        })
    }

    fn width(&mut self, text: &str, font: Font) -> f32 {
        let f = self.font(font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = GdiSize { cx: 0, cy: 0 };
        // SAFETY: our DC and font; the text and size are ours.
        unsafe {
            SelectObject(self.dc, f);
            GetTextExtentPoint32W(self.dc, wide.as_ptr(), wide.len() as i32, &mut size);
        }
        size.cx as f32
    }

    /// Text at `x` with its middle at `mid`.
    fn text(&mut self, x: f32, mid: f32, text: &str, font: Font, (r, g, b): Rgb) {
        let f = self.font(font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let top = mid - font.1 as f32 * if font.0 == BODY_FACE { 0.70 } else { 0.62 };
        // SAFETY: our DC and font; the text is ours.
        unsafe {
            SelectObject(self.dc, f);
            SetTextColor(self.dc, u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16);
            TextOutW(self.dc, x.round() as i32, top.round() as i32, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn text_right(&mut self, right: f32, mid: f32, text: &str, font: Font, rgb: Rgb) {
        let w = self.width(text, font);
        self.text(right - w, mid, text, font, rgb);
    }

    /// `text` cut with "…" to fit `room`.
    fn fitted(&mut self, text: &str, font: Font, room: f32) -> String {
        if self.width(text, font) <= room {
            return text.to_owned();
        }
        let chars: Vec<char> = text.chars().collect();
        for n in (0..chars.len()).rev() {
            let cut = chars[..n].iter().collect::<String>().trim_end().to_owned() + "…";
            if self.width(&cut, font) <= room {
                return cut;
            }
        }
        String::new()
    }

    /// `text` broken into lines no wider than `room`.
    fn wrap(&mut self, text: &str, font: Font, room: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        let cjk = text.chars().any(|c| mothercore_core::i18n::char_width(c) > 1);
        let pieces: Vec<String> =
            if cjk { text.chars().map(String::from).collect() } else { text.split_whitespace().map(|w| format!("{w} ")).collect() };
        for p in pieces {
            let next = format!("{line}{p}");
            if !line.is_empty() && self.width(next.trim_end(), font) > room {
                lines.push(line.trim_end().to_owned());
                line = p;
            } else {
                line = next;
            }
        }
        if !line.trim().is_empty() {
            lines.push(line.trim_end().to_owned());
        }
        lines
    }

    /// `rgb` over pixel `(x, y)` by `a`; `solid`: the pixel becomes as solid as that much of it.
    // One argument per input of this per-frame drawing path.
    #[allow(clippy::too_many_arguments)]
    fn put(px: &mut [u8], w: i32, h: i32, x: i32, y: i32, (r, g, b): Rgb, a: f32, _solid: bool) {
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        let a = a.min(1.0);
        let i = (y * w + x) as usize * 4;
        let p = &mut px[i..i + 4];
        let da = f32::from(p[3]) / 255.0;
        let oa = a + da * (1.0 - a);
        if oa <= 0.0 {
            return;
        }
        let keep = da * (1.0 - a);
        let blend = |dst: u8, src: u8| {
            ((f32::from(src) * a + f32::from(dst) * keep) / oa).round().clamp(0.0, 255.0) as u8
        };
        p[0] = blend(p[0], b);
        p[1] = blend(p[1], g);
        p[2] = blend(p[2], r);
        p[3] = (oa * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    // One argument per input of this per-frame drawing path.
    #[allow(clippy::too_many_arguments)]
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rgb: Rgb, a: f32, solid: bool) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
            let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
            for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
                let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
                Self::put(px, w, h, x, y, rgb, a * cx * cy, solid);
            }
        }
    }

    fn gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, left: Rgb, right: Rgb) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        let span = (x1 - x0).max(1.0);
        for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
            let t = ((x as f32 + 0.5 - x0) / span).clamp(0.0, 1.0);
            let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
            let c = mix_rgb(left, right, t);
            for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
                let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
                Self::put(px, w, h, x, y, c, cx * cy, true);
            }
        }
    }

    // One argument per input of this per-frame drawing path.
    #[allow(clippy::too_many_arguments)]
    fn outline(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, rgb: Rgb, a: f32) {
        self.rect(x0, y0, x1, y0 + t, rgb, a, true);
        self.rect(x0, y1 - t, x1, y1, rgb, a, true);
        self.rect(x0, y0 + t, x0 + t, y1 - t, rgb, a, true);
        self.rect(x1 - t, y0 + t, x1, y1 - t, rgb, a, true);
    }

    /// A shape by its signed distance (negative inside) over its box, smoothed at the edge.
    fn shape(&mut self, (x0, y0, x1, y1): (f32, f32, f32, f32), rgb: Rgb, a: f32, solid: bool, d: impl Fn(f32, f32) -> f32) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        for y in (y0.floor() as i32 - 1).max(0)..(y1.ceil() as i32 + 1).min(h) {
            for x in (x0.floor() as i32 - 1).max(0)..(x1.ceil() as i32 + 1).min(w) {
                let cover = (0.5 - d(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    Self::put(px, w, h, x, y, rgb, a * cover, solid);
                }
            }
        }
    }

    fn capsule(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: Rgb) {
        let r = h / 2.0;
        let (ax, bx, cy) = (x + r, x + w - r, y + r);
        self.shape((x, y, x + w, y + h), rgb, 1.0, true, |px, py| {
            let qx = px.clamp(ax, bx);
            ((px - qx).powi(2) + (py - cy).powi(2)).sqrt() - r
        });
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, rgb: Rgb) {
        self.shape((cx - r, cy - r, cx + r, cy + r), rgb, 1.0, true, |px, py| ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r);
    }

    #[allow(clippy::too_many_arguments)]
    fn round_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, rgb: Rgb, a: f32, solid: bool) {
        let r = r.min((x1 - x0) * 0.5).min((y1 - y0) * 0.5).max(0.0);
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((x1 - x0) * 0.5 - r, (y1 - y0) * 0.5 - r);
        self.shape((x0, y0, x1, y1), rgb, a, solid, |px, py| {
            let dx = (px - cx).abs() - hx;
            let dy = (py - cy).abs() - hy;
            (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - r
        });
    }

    fn finish_rgba(mut self) -> Vec<[u8; 4]> {
        self.px()
            .chunks_exact(4)
            .map(|p| {
                let a = if p[3] == 0 && (p[0] != 0 || p[1] != 0 || p[2] != 0) { 255 } else { p[3] };
                [p[2], p[1], p[0], a]
            })
            .collect()
    }

    fn ring(&mut self, cx: f32, cy: f32, r: f32, t: f32, rgb: Rgb) {
        self.shape((cx - r - t, cy - r - t, cx + r + t, cy + r + t), rgb, 1.0, true, |px, py| {
            (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r).abs() - t / 2.0
        });
    }

    fn line(&mut self, (ax, ay): (f32, f32), (bx, by): (f32, f32), t: f32, rgb: Rgb) {
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let r = t / 2.0;
        let b = (ax.min(bx) - r, ay.min(by) - r, ax.max(bx) + r, ay.max(by) + r);
        self.shape(b, rgb, 1.0, true, |px, py| {
            let s = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
            ((px - ax - s * dx).powi(2) + (py - ay - s * dy).powi(2)).sqrt() - r
        });
    }

    /// A chevron pointing left or right, its middle at `(x, y)`, `h` high.
    fn chevron(&mut self, x: f32, y: f32, h: f32, right: bool, rgb: Rgb) {
        let w = h * 0.45 * if right { 1.0 } else { -1.0 };
        let t = (h * 0.13).max(1.4);
        self.line((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y), t, rgb);
        self.line((x + w / 2.0, y), (x - w / 2.0, y + h / 2.0), t, rgb);
    }

    /// The picture as RGBA: GDI's letters (alpha left at 0) made solid.
    fn finish(mut self) -> Vec<[u8; 4]> {
        self.px().chunks_exact(4).map(|p| [p[2], p[1], p[0], if p[3] == 0 { 255 } else { p[3] }]).collect()
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: objects created by `new` and `font`, deselected before deletion.
        unsafe {
            SelectObject(self.dc, self.old);
            for &f in self.fonts.values() {
                DeleteObject(f);
            }
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

fn mix(a: u8, b: u8, t: f32) -> u8 {
    (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round().clamp(0.0, 255.0) as u8
}

fn mix_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (mix(a.0, b.0, t), mix(a.1, b.1, t), mix(a.2, b.2, t))
}

/// The reference's measures scaled into the picture: `k` reference pixels to one, and the
/// 16:9 area's corner.
#[derive(Clone, Copy)]
struct Geo {
    k: f32,
    ox: f32,
    oy: f32,
    /// The text's own scale ([`TEXTS`]).
    text: f32,
}

impl Geo {
    fn x(&self, v: f32) -> f32 {
        self.ox + v * self.k
    }
    fn y(&self, v: f32) -> f32 {
        self.oy + v * self.k
    }
    fn s(&self, v: f32) -> f32 {
        v * self.k
    }
    fn px(&self, v: f32) -> u32 {
        (v * self.k * self.text).round().max(8.0) as u32
    }
}

/// A row's control at the right of the list, its middle at `mid`.
#[allow(clippy::too_many_arguments)]
fn draw_control(
    c: &mut Canvas,
    geo: Geo,
    control: Control,
    value: &str,
    values: &[String],
    mid: f32,
    arrow_right: f32,
    picked: bool,
    dim: bool,
    font: Font,
    label_end: f32,
    yes_no: (&str, &str),
) {
    let ink = if picked { INK } else if dim { DIM } else { WHITE };
    let chevron_h = geo.s(17.0);
    match control {
        Control::Switch(on) => {
            // The word, then the switch at the right.
            let (x, wd, ht) = (geo.x(875.0), geo.s(61.0), geo.s(28.0));
            let track = if on { PINK } else if picked { (0xB9, 0xA6, 0xBE) } else { (0x8F, 0x7B, 0x96) };
            c.capsule(x, mid - ht / 2.0, wd, ht, track);
            let r = ht / 2.0 - geo.s(3.0);
            let cx = if on { x + wd - ht / 2.0 } else { x + ht / 2.0 };
            c.disc(cx, mid, r, IVORY);
            c.text_right(geo.x(855.0), mid, if on { yes_no.0 } else { yes_no.1 }, font, ink);
        }
        Control::Choice => {
            // As Darner's: the value, its place in the list ("1 / 4"), then both arrows at the right.
            let left = geo.x(arrow_right - 36.0);
            let right = geo.x(arrow_right);
            let at = values.iter().position(|v| v == value);
            let mut end = geo.x(855.0);
            if let (Some(i), true) = (at, values.len() > 1) {
                let count = format!("{}  /  {}", i + 1, values.len());
                c.text_right(end, mid, &count, font, ink);
                end -= c.width(&count, font) + geo.s(26.0);
            }
            let room = (end - label_end - geo.s(40.0)).max(geo.s(200.0));
            let shown = c.fitted(value, font, room);
            c.text_right(end, mid, &shown, font, ink);
            if values.len() > 1 {
                c.chevron(left, mid, chevron_h, false, ink);
                c.chevron(right, mid, chevron_h, true, ink);
            }
        }
    }
}

/// A button's word and its key at the foot, ending at `right`. Where it begins.
#[allow(clippy::too_many_arguments)]
fn foot_button(c: &mut Canvas, geo: Geo, right: f32, mid: f32, word: &str, key: char, pad: bool, px: u32) -> f32 {
    let r = geo.s(17.0) * geo.text;
    let gap = geo.s(14.0) * geo.text;
    let key_font = (HEAD_FACE, geo.px(19.0), 400);
    let boxed = |c: &mut Canvas, k: &str| {
        let kw = c.width(k, key_font);
        let key_w = kw + geo.s(22.0);
        c.outline(right - key_w, mid - r, right, mid + r, geo.s(2.0).max(1.0), WHITE, 1.0);
        c.text(right - key_w + geo.s(11.0), mid, k, key_font, WHITE);
        key_w
    };
    let key_w = if key == 'T' {
        boxed(c, if pad { "LB / RB" } else { "Q / E" })
    } else if pad {
        let cx = right - r;
        c.ring(cx, mid, r - geo.s(1.0), geo.s(2.2), WHITE);
        let k = key.to_string();
        let kf = (HEAD_FACE, geo.px(22.0), 400);
        let kw = c.width(&k, kf);
        c.text(cx - kw / 2.0, mid, &k, kf, WHITE);
        2.0 * r
    } else {
        boxed(
            c,
            match key {
                'A' => "ENTER",
                'X' => "SPACE",
                'Y' => "F",
                _ => "ESC",
            },
        )
    };
    let font = (HEAD_FACE, px, 400);
    let ww = c.width(word, font);
    let x = right - key_w - gap - ww;
    c.text(x, mid, word, font, WHITE);
    x
}

/// The picture of `v` for an output `w` x `h`.
fn paint_old(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if w < 64 || h < 36 {
        return None;
    }
    let mut c = Canvas::new(w, h, v.chinese)?;
    let k = (w as f32 / 1920.0).min(h as f32 / 1080.0);
    let geo = Geo { k, ox: (w as f32 - 1920.0 * k) / 2.0, oy: (h as f32 - 1080.0 * k) / 2.0, text: v.text };
    // The background: the plum gradient (darkest bottom left, lightest top right), see-through.
    {
        let alpha = (255.0 * (1.0 - f32::from(v.see) / 100.0)).round() as u8;
        let (fw, fh) = ((w.max(2) - 1) as f32, (h.max(2) - 1) as f32);
        let px = c.px();
        for y in 0..h as usize {
            let t = y as f32 / fh;
            let (l, r) = (mix_rgb(PLUM_TL, PLUM_BL, t), mix_rgb(PLUM_TR, PLUM_BR, t));
            for x in 0..w as usize {
                let col = mix_rgb(l, r, x as f32 / fw);
                let i = (y * w as usize + x) * 4;
                px[i..i + 4].copy_from_slice(&[col.2, col.1, col.0, alpha]);
            }
        }
    }
    let line_t = geo.s(1.5).max(1.0);
    let tab_font = (TITLE_FACE, geo.px(27.0), 400);
    let heading_font = (HEAD_FACE, geo.px(35.0), 400);
    let label_font = (BODY_FACE, geo.px(24.0), 400);
    let help_font = (BODY_FACE, geo.px(25.0), 400);
    let help_strong = (BODY_FACE, geo.px(25.0), 600);

    // The Mothercore logo, title, and tabs.
    {
        let logo_sz = geo.s(44.0).round().max(16.0) as i32;
        let lx0 = geo.x(33.0).round() as i32;
        let ly0 = (geo.y(45.0) - logo_sz as f32 * 0.5).round() as i32;
        let out = c.px();
        for dy in 0..logo_sz {
            let py = ly0 + dy;
            if py < 0 || py >= h as i32 {
                continue;
            }
            let sy = ((dy as f32 + 0.5) * 64.0 / logo_sz as f32).clamp(0.0, 63.0) as usize;
            for dx in 0..logo_sz {
                let px_x = lx0 + dx;
                if px_x < 0 || px_x >= w as i32 {
                    continue;
                }
                let sx = ((dx as f32 + 0.5) * 64.0 / logo_sz as f32).clamp(0.0, 63.0) as usize;
                let si = (sy * 64 + sx) * 4;
                let sa = f32::from(LOGO_64[si + 3]) / 255.0;
                if sa <= 0.0 {
                    continue;
                }
                let di = ((py as u32 * w + px_x as u32) * 4) as usize;
                let inv = 1.0 - sa;
                // BGRA destination
                out[di] = (f32::from(LOGO_64[si + 2]) * sa + f32::from(out[di]) * inv).round().min(255.0) as u8;
                out[di + 1] = (f32::from(LOGO_64[si + 1]) * sa + f32::from(out[di + 1]) * inv).round().min(255.0) as u8;
                out[di + 2] = (f32::from(LOGO_64[si]) * sa + f32::from(out[di + 2]) * inv).round().min(255.0) as u8;
                out[di + 3] = (255.0 * sa + f32::from(out[di + 3]) * inv).round().min(255.0) as u8;
            }
        }
    }
    let title_font = (TITLE_FACE, geo.px(37.0), 400);
    let tw = c.width(&v.title, title_font);
    c.text(geo.x(88.0), geo.y(45.0), &v.title, title_font, WHITE);
    c.text(geo.x(88.0) + tw + geo.s(18.0), geo.y(47.0), "MOTHERCORE // SYSTEM CORE", (HEAD_FACE, geo.px(20.0), 400), LILAC);
    if let Some(line) = &v.playtime {
        let font = (BODY_FACE, geo.px(24.0), 400);
        let x = geo.x(1884.0) - c.width(line, font);
        c.text(x, geo.y(45.0), line, font, LILAC);
    }
    // As Darner's tab bar: a narrow strip over the list's width, each tab a light see-through
    // block as wide as its name, slanted at both sides, the tab shown white with dark letters.
    // What does not fit is hidden, faded out where it begins; the strip slides so the tab shown
    // is in sight. The keys that turn the tabs at both ends.
    let (ty0, ty1) = (geo.y(77.0), geo.y(112.0));
    let tmid = (ty0 + ty1) / 2.0;
    let (key_l, key_r) = if v.pad { ("LB", "RB") } else { ("Q", "E") };
    let (room0, room1) = (geo.x(76.0), geo.x(985.0));
    let (pad_x, gap, slant, fade) = (geo.s(15.0), geo.s(6.0), geo.s(6.0), geo.s(56.0));
    let widths: Vec<f32> = v.tabs.iter().map(|n| c.width(n, tab_font) + 2.0 * pad_x).collect();
    let mut starts = Vec::with_capacity(widths.len());
    let mut x = 0.0;
    for wd in &widths {
        starts.push(x);
        x += wd + gap;
    }
    let row_len = x - gap;
    let room = room1 - room0;
    let shown_end = starts[v.tab] + widths[v.tab] + if v.tab + 1 < widths.len() { fade } else { 0.0 };
    let shift = (shown_end - room).max(0.0).min((row_len - room).max(0.0));
    // The strip's ground before the tabs: what hidden parts and the fade go back to.
    let (sx0, sx1) = (0u32, ((room1 + slant * 2.0 + geo.s(400.0)) as u32).min(w));
    let (sy0, sy1) = ((ty0.floor() as u32).saturating_sub(1), (ty1.ceil() as u32 + 1).min(h));
    let ground: Vec<[u8; 4]> = {
        let bits = c.px();
        (sy0..sy1)
            .flat_map(|y| (sx0..sx1).map(move |x| (x, y)))
            .map(|(x, y)| {
                let i = ((y * w + x) * 4) as usize;
                [bits[i], bits[i + 1], bits[i + 2], bits[i + 3]]
            })
            .collect()
    };
    for (i, name) in v.tabs.iter().enumerate() {
        let x0 = room0 + starts[i] - shift;
        let x1 = x0 + widths[i];
        if x1 <= room0 - slant || x0 >= room1 + slant {
            continue;
        }
        let active = i == v.tab;
        let (hh, s) = (ty1 - ty0, slant);
        // Both sides lean as "/": the bottom further left than the top.
        c.shape((x0 - s, ty0, x1 + s, ty1), if active { LILAC } else { WHITE }, if active { 1.0 } else { 0.14 }, true, |px, py| {
            let off = s * ((py - ty0) / hh - 0.5);
            (x0 - off - px).max(px - (x1 - off)).max(ty0 - py).max(py - ty1)
        });
        let tw = c.width(name, tab_font);
        c.text(x0 + (widths[i] - tw) / 2.0, tmid, name, tab_font, if active { INK } else { WHITE });
    }
    // Past the ends: the ground again; just inside an end with more hidden past it, a fade to it.
    let (hidden_l, hidden_r) = (shift > 0.5, row_len - shift > room + 0.5);
    {
        let out = c.px();
        for y in sy0..sy1 {
            for x in sx0..sx1 {
                let fx = x as f32 + 0.5;
                let back = if fx < room0 || fx > room1 {
                    1.0
                } else if hidden_r && fx > room1 - fade {
                    (fx - (room1 - fade)) / fade
                } else if hidden_l && fx < room0 + fade {
                    ((room0 + fade) - fx) / fade
                } else {
                    0.0
                };
                if back > 0.0 {
                    let g = ground[((y - sy0) * (sx1 - sx0) + (x - sx0)) as usize];
                    let (i, k) = (((y * w + x) * 4) as usize, back.min(1.0));
                    for b in 0..3 {
                        out[i + b] = (f32::from(out[i + b]) * (1.0 - k) + f32::from(g[b]) * k).round() as u8;
                    }
                    // GDI's letters leave the alpha at 0: the ground's is kept.
                    out[i + 3] = g[3].max(out[i + 3]);
                }
            }
        }
    }
    let right_key = (room0 + row_len.min(room) + geo.s(35.0)).min(room1 + geo.s(35.0));
    for (kname, kx) in [(key_l, geo.x(48.0)), (key_r, right_key)] {
        let kf = (HEAD_FACE, geo.px(19.0), 700);
        let kw = c.width(kname, kf);
        let (bw, bh) = ((kw + geo.s(12.0)).max(geo.s(30.0)), geo.s(22.0));
        c.rect(kx - bw / 2.0, tmid - bh / 2.0, kx + bw / 2.0, tmid + bh / 2.0, WHITE, 1.0, true);
        c.text(kx - kw / 2.0, tmid, kname, kf, INK);
    }

    let (top, bottom) = (LIST_TOP, LIST_BOTTOM);
    let ys = &v.layout.bounds;
    let scroll = v.layout.scroll;
    let content_end = ys.last().map_or(top, |&(_, end)| end);
    let (lx0, lx1): (f32, f32) = (33.0, 970.0);
    let arrow_right = 925.0;
    let yes_no = (t("menu.choice.on"), t("menu.choice.off"));
    let mut counter = (0, 0);
    for (i, (l, &(y0, y1))) in v.lines.iter().zip(ys).enumerate() {
        if matches!(l, Line::Row { .. }) {
            counter.1 += 1;
            if i == v.picked {
                counter.0 = counter.1;
            }
        }
        let (y0, y1) = (y0 - scroll, y1 - scroll);
        if y0 < top - 0.5 || y1 > bottom + 0.5 {
            continue;
        }
        // A heading is not left at the foot without its first row.
        if matches!(l, Line::Heading(_)) && ys.get(i + 1).is_some_and(|&(_, next)| next - scroll > bottom + 0.5) {
            continue;
        }
        let mid = geo.y((y0 + y1) / 2.0);
        match l {
            Line::Heading(title) => c.text(geo.x(lx0), geo.y(y0 + 35.0), title, heading_font, WHITE),
            Line::Row { label, value, values, control, dim, pending } => {
                let picked = i == v.picked;
                let ink = if picked { INK } else if *dim { DIM } else { WHITE };
                if picked {
                    c.gradient(geo.x(lx0), geo.y(y0 + 2.0), geo.x(lx1), geo.y(y1 - 2.0), IVORY, LILAC);
                } else {
                    c.rect(geo.x(lx0), geo.y(y1) - line_t, geo.x(950.0), geo.y(y1), WHITE, 0.18, false);
                }
                if *pending {
                    c.disc(geo.x(lx0 + 7.0), mid, geo.s(3.5), PINK);
                }
                let label = c.fitted(label, label_font, geo.s(520.0));
                c.text(geo.x(lx0 + 16.0), mid, &label, label_font, ink);
                let label_end = geo.x(lx0 + 16.0) + c.width(&label, label_font);
                draw_control(&mut c, geo, *control, value, values, mid, arrow_right, picked, *dim, label_font, label_end, yes_no);
            }
        }
    }
    // Where the row picked is in the list, under it at the left: "17 / 24".
    if counter.0 > 0 {
        let (cf, cy) = ((BODY_FACE, geo.px(23.0), 400), geo.y(879.0));
        let here = counter.0.to_string();
        let rest = format!("  /  {}", counter.1);
        c.text(geo.x(lx0), cy, &here, cf, WHITE);
        let hw = c.width(&here, cf);
        c.text(geo.x(lx0) + hw, cy, &rest, cf, DIM);
    }
    // More above or below: a thin light bar at the list's right, as long as the part shown.
    let total = content_end - top;
    if total > bottom - top + 0.5 {
        let (bx0, bx1) = (geo.x(978.0), geo.x(985.0));
        let shown = (bottom - top) / total;
        let t0 = top + (bottom - top) * (scroll / total);
        let t1 = (t0 + (bottom - top) * shown).min(bottom);
        c.rect(bx0, geo.y(t0), bx1, geo.y(t1), WHITE, 0.3, true);
    }

    // The help on the right: the title level with the first heading, a pink line under it,
    // then the text 39 a line.
    let (hx0, hx1): (f32, f32) = (1182.0, 1869.0);
    let mut hy = top;
    c.text(geo.x(hx0), geo.y(hy + 35.0), &v.help_title, heading_font, WHITE);
    c.rect(geo.x(hx0), geo.y(hy + 63.0), geo.x(hx1), geo.y(hy + 63.0) + line_t, PINK, 0.9, true);
    hy += 109.0;
    let step = 39.0;
    for l in c.wrap(&v.help_text, help_font, geo.s(hx1 - hx0)) {
        c.text(geo.x(hx0), geo.y(hy), &l, help_font, WHITE);
        hy += step;
    }
    if v.options.len() > 1 {
        hy += 18.0;
        c.text(geo.x(hx0), geo.y(hy), &v.words.options, help_strong, WHITE);
        hy += 40.0;
        for (n, (o, current)) in v.options.iter().enumerate() {
            if hy > 960.0 {
                break;
            }
            if v.choosing == Some(n) {
                c.rect(geo.x(hx0), geo.y(hy - 19.0), geo.x(hx1), geo.y(hy + 19.0), WHITE, 0.25, true);
                c.rect(geo.x(hx0), geo.y(hy - 19.0), geo.x(hx0 + 6.0), geo.y(hy + 19.0), PINK, 0.9, true);
            }
            c.text(geo.x(hx0 + 26.0), geo.y(hy), o, if *current { help_strong } else { help_font }, if *current { IVORY } else { WHITE });
            hy += 38.0;
        }
    }
    if !v.notes.is_empty() {
        hy += 18.0;
        for note in &v.notes {
            // A line after a tab: plain help under the pink warning, in white.
            let (warn, plain) = note.split_once('\t').unwrap_or((note.as_str(), ""));
            for (part, ink, f) in [(warn, PINK, (BODY_FACE, geo.px(23.0), 400)), (plain, WHITE, help_font)] {
                for l in c.wrap(part, f, geo.s(hx1 - hx0)) {
                    if hy > 990.0 {
                        break;
                    }
                    c.text(geo.x(hx0), geo.y(hy), &l, f, ink);
                    hy += step;
                }
            }
        }
    }

    // The foot: what the menu says, and the buttons.
    let foot_mid = geo.y(1036.0);
    let foot_px = geo.px(30.0);
    let mut right = geo.x(1884.0);
    for (word, key) in v.words.buttons.iter().rev() {
        right = foot_button(&mut c, geo, right, foot_mid, word, *key, v.pad, foot_px);
        right -= geo.s(36.0);
    }
    if let Some(note) = &v.foot_note {
        let f = (BODY_FACE, geo.px(24.0), 400);
        let beside = right - geo.x(33.0);
        let (mid, room) = if c.width(note, f) <= beside { (foot_mid, beside) } else { (geo.y(990.0), geo.s(1851.0)) };
        let note = c.fitted(note, f, room);
        c.text(geo.x(33.0), mid, &note, f, PINK);
    }

    // Reset the tab? Over all of it.
    if v.ask_reset {
        c.rect(0.0, 0.0, w as f32, h as f32, (0x72, 0x3A, 0x60), 1.0, true);
        let big = (HEAD_FACE, geo.px(80.0), 400);
        let mut yy = 448.0;
        for l in c.wrap(&v.words.reset_title, big, geo.s(900.0)) {
            c.text(geo.x(480.0), geo.y(yy), &l, big, WHITE);
            yy += 86.0;
        }
        let ly = yy - 86.0 + 53.0;
        c.gradient(geo.x(480.0), geo.y(ly), geo.x(1130.0), geo.y(ly) + geo.s(2.0).max(1.0), PINK, mix_rgb(PINK, (0x72, 0x3A, 0x60), 0.8));
        let mut ty = ly + 45.0;
        for l in c.wrap(&v.words.reset_text, help_font, geo.s(620.0)) {
            c.text(geo.x(480.0), geo.y(ty), &l, help_font, WHITE);
            ty += 39.0;
        }
        let mut right = geo.x(1884.0);
        right = foot_button(&mut c, geo, right, foot_mid, &v.words.no, 'B', v.pad, foot_px);
        right -= geo.s(36.0);
        foot_button(&mut c, geo, right, foot_mid, &v.words.yes, 'A', v.pad, foot_px);
    }
    Some((w, h, c.finish()))
}


// ------------------------------------------------- centered card (new + modern)

const REF_W: f32 = 1152.0;
const REF_H: f32 = 886.0;
const CARD_BG: Rgb = (9, 15, 26);
const CARD_BG2: Rgb = (14, 24, 39);
const CARD_LINE: Rgb = (42, 66, 94);
const GREEN: Rgb = (52, 211, 153);
const AMBER: Rgb = (251, 191, 36);

#[derive(Clone, Copy)]
struct CardLayout {
    x0: f32,
    y0: f32,
    k: f32,
    text: f32,
}

impl CardLayout {
    /// `w` x `h` are the swap chain's native output pixels (e.g. 1920x1080 or
    /// 2560x1440): the card is laid out at 60% of that width directly in those
    /// pixels, never in a fixed 1920x1080 intermediate that is later rescaled.
    fn of(w: u32, h: u32, text: f32) -> CardLayout {
        let ww = w as f32;
        let hh = h as f32;
        let mut k = (ww * 0.60 / REF_W).max(0.15);
        let mut cw = ww * 0.60;
        let mut ch = REF_H * k;
        if ch > hh * 0.88 {
            ch = hh * 0.88;
            k = ch / REF_H;
            cw = REF_W * k;
        }
        CardLayout { x0: (ww - cw) * 0.5, y0: (hh - ch) * 0.5, k, text }
    }
    fn x(&self, v: f32) -> f32 {
        self.x0 + v * self.k
    }
    fn y(&self, v: f32) -> f32 {
        self.y0 + v * self.k
    }
    fn s(&self, v: f32) -> f32 {
        v * self.k
    }
    fn px(&self, size: f32) -> f32 {
        (size * self.k * self.text).max(7.0)
    }
}

trait Backend {
    fn text_width(&mut self, text: &str, px: f32, bold: bool) -> f32;
    fn draw_text(&mut self, x: f32, mid: f32, text: &str, px: f32, bold: bool, color: Rgb, alpha: f32);
    fn text_right(&mut self, right: f32, mid: f32, text: &str, px: f32, bold: bool, color: Rgb, alpha: f32) {
        let w = self.text_width(text, px, bold);
        self.draw_text(right - w, mid, text, px, bold, color, alpha);
    }
    fn fitted(&mut self, text: &str, px: f32, bold: bool, room: f32) -> String {
        if self.text_width(text, px, bold) <= room {
            return text.to_owned();
        }
        let chars: Vec<char> = text.chars().collect();
        for n in (0..chars.len()).rev() {
            let cut = chars[..n].iter().collect::<String>().trim_end().to_owned() + "...";
            if self.text_width(&cut, px, bold) <= room {
                return cut;
            }
        }
        String::new()
    }
    fn wrap(&mut self, text: &str, px: f32, bold: bool, room: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        let cjk = text.chars().any(|c| mothercore_core::i18n::char_width(c) > 1);
        let pieces: Vec<String> =
            if cjk { text.chars().map(String::from).collect() } else { text.split_whitespace().map(|w| format!("{w} ")).collect() };
        for p in pieces {
            let next = format!("{line}{p}");
            if !line.is_empty() && self.text_width(next.trim_end(), px, bold) > room {
                lines.push(line.trim_end().to_owned());
                line = p;
            } else {
                line = next;
            }
        }
        if !line.trim().is_empty() {
            lines.push(line.trim_end().to_owned());
        }
        lines
    }
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: Rgb, alpha: f32);
    fn round_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, color: Rgb, alpha: f32);
    fn line(&mut self, ax: f32, ay: f32, bx: f32, by: f32, thick: f32, color: Rgb, alpha: f32);
    fn circle(&mut self, cx: f32, cy: f32, r: f32, color: Rgb, alpha: f32);
    fn logo(&mut self, x: f32, y: f32, size: f32, alpha: f32);
    fn finish(self) -> Vec<[u8; 4]>;
}

fn blend_straight(dst: &mut [u8; 4], color: Rgb, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let da = f32::from(dst[3]) / 255.0;
    let oa = a + da * (1.0 - a);
    if oa <= 0.0 {
        return;
    }
    let ch = |d: u8, s: u8| {
        ((f32::from(s) * a + f32::from(d) * da * (1.0 - a)) / oa).round().clamp(0.0, 255.0) as u8
    };
    dst[0] = ch(dst[0], color.0);
    dst[1] = ch(dst[1], color.1);
    dst[2] = ch(dst[2], color.2);
    dst[3] = (oa * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// Pure-Rust CPU renderer: rounded shapes, lines, and the overlay's hand-drawn bitmap font.
/// No GDI or other OS drawing calls.
struct RustCanvas {
    w: i32,
    h: i32,
    px: Vec<[u8; 4]>,
}

impl RustCanvas {
    fn new(w: u32, h: u32) -> RustCanvas {
        RustCanvas { w: w as i32, h: h as i32, px: vec![[0; 4]; (w * h) as usize] }
    }
    fn put(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || alpha <= 0.0 {
            return;
        }
        blend_straight(&mut self.px[(y * self.w + x) as usize], color, alpha);
    }
    #[allow(clippy::too_many_arguments)]
    fn sdf(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: Rgb, alpha: f32, d: impl Fn(f32, f32) -> f32) {
        for y in (y0.floor() as i32 - 1).max(0)..(y1.ceil() as i32 + 1).min(self.h) {
            for x in (x0.floor() as i32 - 1).max(0)..(x1.ceil() as i32 + 1).min(self.w) {
                let cov = (0.5 - d(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.put(x, y, color, alpha * cov);
                }
            }
        }
    }
    fn mono_metrics(px: f32) -> (f32, f32) {
        let gh = (px * 1.12).max(7.0);
        let gw = (gh * 10.0 / 18.0).max(4.0);
        let adv = (gw + (px * 0.09).max(0.8)).max(1.0);
        (gw, adv)
    }
}

impl Backend for RustCanvas {
    fn text_width(&mut self, text: &str, px: f32, _bold: bool) -> f32 {
        let (_, adv) = Self::mono_metrics(px);
        text.chars().count() as f32 * adv
    }
    fn draw_text(&mut self, x: f32, mid: f32, text: &str, px: f32, bold: bool, color: Rgb, alpha: f32) {
        let (gw, adv) = Self::mono_metrics(px);
        let gh = (px * 1.12).max(7.0);
        let gh_i = gh.ceil() as i32;
        let gw_i = gw.ceil() as i32;
        let y0 = (mid - gh * 0.5).round() as i32;
        let mut cx = x.round() as i32;
        for ch in text.chars() {
            if ch != ' ' {
                let mask = mothercore_gpu::overlay::bitmap_glyph(ch);
                for gy in 0..gh_i {
                    let sy = (((gy as f32 + 0.5) * 18.0 / gh_i as f32) as usize).min(17);
                    let py = y0 + gy;
                    if py < 0 || py >= self.h {
                        continue;
                    }
                    for gx in 0..gw_i {
                        let sx = (((gx as f32 + 0.5) * 10.0 / gw_i as f32) as usize).min(9);
                        if mask[sy][sx] {
                            let ax = cx + gx;
                            self.put(ax, py, color, alpha);
                            if bold {
                                self.put(ax + 1, py, color, alpha * 0.55);
                            }
                        }
                    }
                }
            }
            cx += adv.round() as i32;
        }
    }
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: Rgb, alpha: f32) {
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(self.h) {
            let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
            for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(self.w) {
                let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
                self.put(x, y, color, alpha * cx * cy);
            }
        }
    }
    fn round_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, color: Rgb, alpha: f32) {
        let r = r.min((x1 - x0) * 0.5).min((y1 - y0) * 0.5).max(0.0);
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((x1 - x0) * 0.5 - r, (y1 - y0) * 0.5 - r);
        self.sdf(x0, y0, x1, y1, color, alpha, |px, py| {
            let dx = (px - cx).abs() - hx;
            let dy = (py - cy).abs() - hy;
            (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - r
        });
    }
    fn line(&mut self, ax: f32, ay: f32, bx: f32, by: f32, thick: f32, color: Rgb, alpha: f32) {
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let r = thick * 0.5;
        self.sdf(
            ax.min(bx) - r,
            ay.min(by) - r,
            ax.max(bx) + r,
            ay.max(by) + r,
            color,
            alpha,
            |px, py| {
                let s = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
                ((px - ax - s * dx).powi(2) + (py - ay - s * dy).powi(2)).sqrt() - r
            },
        );
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32, color: Rgb, alpha: f32) {
        self.sdf(cx - r, cy - r, cx + r, cy + r, color, alpha, |px, py| {
            ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r
        });
    }
    fn logo(&mut self, x: f32, y: f32, size: f32, alpha: f32) {
        let sz = size.round().max(1.0) as i32;
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        for dy in 0..sz {
            let py = y0 + dy;
            if py < 0 || py >= self.h {
                continue;
            }
            let sy = (((dy as f32 + 0.5) * 64.0 / sz as f32) as usize).min(63);
            for dx in 0..sz {
                let px = x0 + dx;
                if px < 0 || px >= self.w {
                    continue;
                }
                let sx = (((dx as f32 + 0.5) * 64.0 / sz as f32) as usize).min(63);
                let si = (sy * 64 + sx) * 4;
                let a = f32::from(LOGO_64[si + 3]) / 255.0 * alpha;
                if a > 0.0 {
                    let col = (LOGO_64[si], LOGO_64[si + 1], LOGO_64[si + 2]);
                    self.put(px, py, col, a);
                }
            }
        }
    }
    fn finish(self) -> Vec<[u8; 4]> {
        self.px
    }
}

struct GdiBackend {
    c: Canvas,
}

impl GdiBackend {
    fn new(w: u32, h: u32, chinese: bool) -> Option<GdiBackend> {
        let mut c = Canvas::new(w, h, chinese)?;
        c.px().fill(0);
        Some(GdiBackend { c })
    }
    fn font(px: f32, bold: bool) -> Font {
        ("Consolas", px.round().max(7.0) as u32, if bold { 700 } else { 400 })
    }
}

impl Backend for GdiBackend {
    fn text_width(&mut self, text: &str, px: f32, bold: bool) -> f32 {
        self.c.width(text, Self::font(px, bold))
    }
    fn draw_text(&mut self, x: f32, mid: f32, text: &str, px: f32, bold: bool, color: Rgb, alpha: f32) {
        if alpha <= 0.04 {
            return;
        }
        let f = Self::font(px, bold);
        self.c.text(x, mid, text, f, color);
    }
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: Rgb, alpha: f32) {
        self.c.rect(x0, y0, x1, y1, color, alpha, alpha >= 0.99);
    }
    fn round_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, color: Rgb, alpha: f32) {
        self.c.round_rect(x0, y0, x1, y1, r, color, alpha, alpha >= 0.99);
    }
    fn line(&mut self, ax: f32, ay: f32, bx: f32, by: f32, thick: f32, color: Rgb, alpha: f32) {
        if alpha <= 0.04 {
            return;
        }
        self.c.line((ax, ay), (bx, by), thick, color);
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32, color: Rgb, alpha: f32) {
        if alpha <= 0.04 {
            return;
        }
        self.c.disc(cx, cy, r, color);
    }
    fn logo(&mut self, x: f32, y: f32, size: f32, alpha: f32) {
        let sz = size.round().max(1.0) as i32;
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        let (w, h) = (self.c.w, self.c.h);
        let out = self.c.px();
        for dy in 0..sz {
            let py = y0 + dy;
            if py < 0 || py >= h {
                continue;
            }
            let sy = (((dy as f32 + 0.5) * 64.0 / sz as f32) as usize).min(63);
            for dx in 0..sz {
                let px = x0 + dx;
                if px < 0 || px >= w {
                    continue;
                }
                let sx = (((dx as f32 + 0.5) * 64.0 / sz as f32) as usize).min(63);
                let si = (sy * 64 + sx) * 4;
                let sa = f32::from(LOGO_64[si + 3]) / 255.0 * alpha;
                if sa <= 0.0 {
                    continue;
                }
                let di = ((py * w + px) * 4) as usize;
                let inv = 1.0 - sa;
                out[di] = (f32::from(LOGO_64[si + 2]) * sa + f32::from(out[di]) * inv).round().min(255.0) as u8;
                out[di + 1] = (f32::from(LOGO_64[si + 1]) * sa + f32::from(out[di + 1]) * inv).round().min(255.0) as u8;
                out[di + 2] = (f32::from(LOGO_64[si]) * sa + f32::from(out[di + 2]) * inv).round().min(255.0) as u8;
                let old = f32::from(out[di + 3]);
                out[di + 3] = (255.0 * sa + old * inv).round().min(255.0) as u8;
            }
        }
    }
    fn finish(self) -> Vec<[u8; 4]> {
        self.c.finish_rgba()
    }
}

fn chevron<B: Backend>(b: &mut B, x: f32, mid: f32, h: f32, right: bool, color: Rgb, alpha: f32) {
    let w = h * 0.45 * if right { 1.0 } else { -1.0 };
    let t = (h * 0.14).max(1.2);
    b.line(x - w / 2.0, mid - h / 2.0, x + w / 2.0, mid, t, color, alpha);
    b.line(x + w / 2.0, mid, x - w / 2.0, mid + h / 2.0, t, color, alpha);
}

/// The shared scene of both `new` (GDI) and `modern` (pure-Rust): 60% screen-centered
/// frosted card, 5-section left nav, monospace rows, badges, help column and reset dialog.
fn draw_card<B: Backend>(v: &View, w: u32, h: u32, b: &mut B) {
    let l = CardLayout::of(w, h, v.text);
    // Drop shadow, card border, translucent dark frosted card and top inner highlight.
    b.round_rect(l.x(-1.0), l.y(-1.0), l.x(REF_W + 1.0), l.y(REF_H + 1.0), l.s(15.0), CARD_LINE, 0.55);
    let alpha = (0.94 - f32::from(v.see) / 100.0 * 0.55).clamp(0.35, 0.95);
    b.round_rect(l.x(0.0), l.y(0.0), l.x(REF_W), l.y(REF_H), l.s(13.5), CARD_BG, alpha);
    b.round_rect(l.x(2.0), l.y(2.0), l.x(REF_W - 2.0), l.y(REF_H - 2.0), l.s(12.0), CARD_BG2, 0.30);
    b.line(l.x(20.0), l.y(1.7), l.x(REF_W - 20.0), l.y(1.7), l.s(1.0), WHITE, 0.16);

    // Header: logo, title, subtitle, playtime and status badges.
    b.logo(l.x(18.0), l.y(12.0), l.s(34.0), 1.0);
    let mut entries: Vec<(&str, Rgb)> = vec![
        (&v.badge_profile, LILAC),
        (&v.badge_gate, if v.badge_gate_ok { GREEN } else { AMBER }),
        (&v.badge_overlay, LILAC),
        (&v.badge_style, LILAC),
    ];
    if let Some(next) = &v.badge_next {
        entries.push((next.as_str(), AMBER));
    }
    let gap = l.s(5.0);
    let badge_h = l.s(22.0);
    let widths: Vec<f32> = entries.iter().map(|(t, _)| b.text_width(t, l.px(11.0), true) + l.s(16.0)).collect();
    let total = widths.iter().sum::<f32>() + gap * (entries.len() as f32 - 1.0);
    let title_room = (l.x(REF_W - 18.0) - total - l.s(18.0) - l.x(60.0)).max(l.s(180.0));
    let title_shown = b.fitted("MOTHERCORE // CONTROL CENTER", l.px(20.0), true, title_room);
    b.draw_text(l.x(60.0), l.y(27.0), &title_shown, l.px(20.0), true, WHITE, 1.0);
    b.draw_text(l.x(60.0), l.y(48.0), "F10 / IN-GAME SETTINGS / SHARED SETTINGS.INI", l.px(11.5), false, DIM, 0.95);
    if let Some(pt) = &v.playtime {
        b.text_right(l.x(REF_W - 18.0), l.y(49.0), pt, l.px(11.5), false, LILAC, 0.95);
    }
    let mut bx = l.x(REF_W - 18.0) - total;
    let by = l.y(13.0);
    for ((text, col), wd) in entries.iter().zip(widths) {
        b.round_rect(bx, by, bx + wd, by + badge_h, l.s(5.0), *col, 0.15);
        b.line(bx + l.s(5.0), by + badge_h, bx + wd - l.s(5.0), by + badge_h, l.s(1.0), *col, 0.55);
        let shown = b.fitted(text, l.px(11.0), true, wd - l.s(10.0));
        b.draw_text(bx + l.s(8.0), by + badge_h * 0.5, &shown, l.px(11.0), true, *col, 1.0);
        bx += wd + gap;
    }
    b.line(l.x(18.0), l.y(62.0), l.x(REF_W - 18.0), l.y(62.0), l.s(1.0), CARD_LINE, 0.9);

    // Left 5-section navigation.
    let nav_x0 = l.x(12.0);
    let nav_x1 = l.x(202.0);
    let nav_h = l.s(34.0);
    let mut ny = l.y(72.0);
    for (i, name) in v.tabs.iter().enumerate() {
        let active = i == v.tab;
        let y0 = ny;
        let y1 = y0 + nav_h;
        if active {
            b.round_rect(nav_x0, y0, nav_x1, y1, l.s(8.0), (17, 38, 58), 0.96);
            b.rect(nav_x0, y0 + l.s(6.0), nav_x0 + l.s(3.0), y1 - l.s(6.0), LILAC, 1.0);
        }
        b.circle(l.x(26.0), y0 + nav_h * 0.5, l.s(3.4), if active { LILAC } else { DIM }, if active { 1.0 } else { 0.7 });
        let label = upper(name, v.chinese);
        let shown = b.fitted(&label, l.px(13.0), true, l.s(158.0));
        b.draw_text(l.x(36.0), y0 + nav_h * 0.5, &shown, l.px(13.0), true, if active { WHITE } else { DIM }, if active { 1.0 } else { 0.88 });
        ny = y1 + l.s(4.0);
    }

    // Main scrolling row list.
    let (lx0, lx1) = (l.x(208.0), l.x(820.0));
    let top = LIST_TOP;
    let bottom = LIST_BOTTOM;
    let scroll = v.layout.scroll;
    let ys = &v.layout.bounds;
    let content_end = ys.last().map_or(top, |&(_, end)| end);
    let yes_no = (t("menu.choice.on"), t("menu.choice.off"));
    let mut counter = (0usize, 0usize);
    for (i, (line, &(y0, y1))) in v.lines.iter().zip(ys).enumerate() {
        if matches!(line, Line::Row { .. }) {
            counter.1 += 1;
            if i == v.picked {
                counter.0 = counter.1;
            }
        }
        let (y0, y1) = (y0 - scroll, y1 - scroll);
        if y0 < top - 0.5 || y1 > bottom + 0.5 {
            continue;
        }
        if matches!(line, Line::Heading(_)) && ys.get(i + 1).is_some_and(|&(_, next)| next - scroll > bottom + 0.5) {
            continue;
        }
        match line {
            Line::Heading(title) => {
                let shown = b.fitted(title, l.px(12.0), true, lx1 - lx0);
                b.draw_text(l.x(214.0), l.y(y0 + HEAD_H * 0.5), &shown, l.px(12.0), true, LILAC, 0.95);
                b.line(lx0, l.y(y0 + HEAD_H - 2.0), lx1, l.y(y0 + HEAD_H - 2.0), l.s(1.0), CARD_LINE, 0.65);
            }
            Line::Row { label, value, values, control, dim, pending } => {
                let picked = i == v.picked;
                let row_top = l.y(y0 + 1.0);
                let row_bot = l.y(y1 - 3.0);
                let mid = (row_top + row_bot) * 0.5;
                let ink = if picked { WHITE } else if *dim { DIM } else { IVORY };
                if picked {
                    b.round_rect(l.x(208.0), row_top, l.x(820.0), row_bot, l.s(6.0), (20, 48, 68), 0.82);
                    b.rect(l.x(208.0), row_top + l.s(5.0), l.x(211.0), row_bot - l.s(5.0), LILAC, 1.0);
                } else {
                    b.line(l.x(212.0), l.y(y1 - 3.0), l.x(816.0), l.y(y1 - 3.0), l.s(1.0), WHITE, 0.06);
                }
                if *pending {
                    b.circle(l.x(219.0), mid, l.s(2.6), PINK, 1.0);
                }
                let label_x = l.x(if *pending { 226.0 } else { 216.0 });
                match control {
                    Control::Switch(on) => {
                        let sw = l.s(42.0);
                        let sh = l.s(20.0);
                        let sx = l.x(756.0);
                        let sy = mid - sh * 0.5;
                        let track = if *on { PINK } else { (43, 58, 78) };
                        b.round_rect(sx, sy, sx + sw, sy + sh, sh * 0.5, track, 0.95);
                        let r = sh * 0.5 - l.s(2.5);
                        let knob_x = if *on { sx + sw - sh * 0.5 } else { sx + sh * 0.5 };
                        b.circle(knob_x, mid, r, IVORY, 1.0);
                        let word = if *on { yes_no.0 } else { yes_no.1 };
                        b.text_right(l.x(746.0), mid, word, l.px(11.0), true, ink, 0.95);
                        let room = (l.x(746.0) - label_x - l.s(48.0)).max(l.s(80.0));
                        let shown = b.fitted(label, l.px(13.0), false, room);
                        b.draw_text(label_x, mid, &shown, l.px(13.0), false, ink, 1.0);
                    }
                    Control::Choice => {
                        let count = values.iter().position(|x| x == value).filter(|_| values.len() > 1).map(|idx| format!("{} / {}", idx + 1, values.len()));
                        let mut value_end = l.x(798.0);
                        if let Some(count) = &count {
                            let cw = b.text_width(count, l.px(11.0), true);
                            b.text_right(l.x(752.0), mid, count, l.px(11.0), true, ink, 0.78);
                            value_end = l.x(752.0) - cw - l.s(12.0);
                        }
                        let room = (value_end - label_x - l.s(16.0)).max(l.s(80.0));
                        let value_shown = b.fitted(value, l.px(13.0), true, room.min(l.s(250.0)));
                        b.text_right(value_end, mid, &value_shown, l.px(13.0), true, ink, 1.0);
                        if values.len() > 1 {
                            let ch = l.s(10.5);
                            chevron(b, l.x(760.0), mid, ch, false, ink, 0.9);
                            chevron(b, l.x(796.0), mid, ch, true, ink, 0.9);
                        }
                        let shown = b.fitted(label, l.px(13.0), false, room.min((value_end - label_x - l.s(136.0)).max(l.s(80.0))));
                        b.draw_text(label_x, mid, &shown, l.px(13.0), false, ink, 1.0);
                    }
                }
            }
        }
    }
    if counter.0 > 0 {
        let here = counter.0.to_string();
        let rest = format!("  /  {}", counter.1);
        let f = l.px(11.5);
        b.draw_text(l.x(212.0), l.y(836.0), &here, f, true, WHITE, 0.95);
        let hw = b.text_width(&here, f, true);
        b.draw_text(l.x(212.0) + hw, l.y(836.0), &rest, f, false, DIM, 0.95);
    }
    let total = content_end - top;
    if total > bottom - top + 0.5 {
        let sx = l.x(824.0);
        let sw = l.s(4.0);
        let shown = (bottom - top) / total;
        let t0 = top + (bottom - top) * (scroll / total);
        let t1 = (t0 + (bottom - top) * shown).min(bottom);
        b.rect(sx, l.y(t0), sx + sw, l.y(t1), LILAC, 0.42);
    }

    // Right help / inspector column.
    let (hx0, hx1) = (l.x(846.0), l.x(1134.0));
    let mut hy = 80.0f32;
    let title_shown = b.fitted(&v.help_title, l.px(18.0), true, hx1 - hx0);
    b.draw_text(hx0, l.y(hy + 8.0), &title_shown, l.px(18.0), true, WHITE, 1.0);
    hy += 30.0;
    b.line(hx0, l.y(hy), hx1, l.y(hy), l.s(1.6), PINK, 0.85);
    hy += 14.0;
    let help_px = l.px(12.5);
    for line in b.wrap(&v.help_text, help_px, false, hx1 - hx0) {
        if hy > 648.0 {
            break;
        }
        b.draw_text(hx0, l.y(hy), &line, help_px, false, IVORY, 0.96);
        hy += help_px * 1.45;
    }
    if v.options.len() > 1 {
        hy += 10.0;
        b.draw_text(hx0, l.y(hy), &v.words.options, l.px(12.0), true, LILAC, 0.95);
        hy += 24.0;
        for (n, (option, current)) in v.options.iter().enumerate() {
            if hy > 766.0 {
                break;
            }
            if v.choosing == Some(n) {
                b.round_rect(hx0 - l.s(4.0), l.y(hy - 12.0), hx1, l.y(hy + 12.0), l.s(4.0), (28, 60, 82), 0.86);
                b.rect(hx0 - l.s(4.0), l.y(hy - 12.0), hx0, l.y(hy + 12.0), PINK, 0.9);
            }
            let shown = b.fitted(option, l.px(12.5), *current, hx1 - hx0 - l.s(8.0));
            b.draw_text(hx0 + l.s(4.0), l.y(hy), &shown, l.px(12.5), *current, if *current { LILAC } else { IVORY }, if *current { 1.0 } else { 0.86 });
            hy += 26.0;
        }
    }
    if !v.notes.is_empty() {
        hy += 8.0;
        for note in &v.notes {
            let (warn, plain) = note.split_once('\t').unwrap_or((note.as_str(), ""));
            let warn_col = if warn.to_ascii_lowercase().contains("non-parity") { AMBER } else { PINK };
            for (part, ink, bold) in [(warn, warn_col, true), (plain, IVORY, false)] {
                let note_px = l.px(12.0);
                for line in b.wrap(part, note_px, bold, hx1 - hx0) {
                    if hy > 824.0 {
                        break;
                    }
                    b.draw_text(hx0, l.y(hy), &line, note_px, bold, ink, 0.96);
                    hy += note_px * 1.45;
                }
            }
        }
    }

    // Footer: note and compact key hints.
    b.line(l.x(18.0), l.y(848.0), l.x(REF_W - 18.0), l.y(848.0), l.s(1.0), CARD_LINE, 0.75);
    if let Some(note) = &v.foot_note {
        let shown = b.fitted(note, l.px(11.5), true, l.s(520.0));
        b.draw_text(l.x(20.0), l.y(867.0), &shown, l.px(11.5), true, PINK, 0.96);
    }
    let mut hints = Vec::new();
    for key in ['T', 'A', 'B', 'Y'] {
        if let Some((word, _)) = v.words.buttons.iter().find(|(_, k)| *k == key) {
            hints.push(format!("{key} {}", word.to_uppercase()));
        }
    }
    let hint_text = hints.join("   ");
    b.text_right(l.x(REF_W - 18.0), l.y(867.0), &hint_text, l.px(11.0), false, DIM, 0.92);

    // Reset confirmation dialog over the card.
    if v.ask_reset {
        b.round_rect(l.x(0.0), l.y(0.0), l.x(REF_W), l.y(REF_H), l.s(13.0), (4, 8, 14), 0.78);
        let (dx0, dy0, dx1, dy1) = (l.x(292.0), l.y(262.0), l.x(860.0), l.y(618.0));
        b.round_rect(dx0 - l.s(1.0), dy0 - l.s(1.0), dx1 + l.s(1.0), dy1 + l.s(1.0), l.s(15.0), CARD_LINE, 0.85);
        b.round_rect(dx0, dy0, dx1, dy1, l.s(13.0), (11, 19, 31), 0.98);
        let cx = l.x(334.0);
        let mut ty = 302.0;
        for line in b.wrap(&v.words.reset_title, l.px(28.0), true, dx1 - dx0 - l.s(84.0)) {
            b.draw_text(cx, l.y(ty), &line, l.px(28.0), true, WHITE, 1.0);
            ty += 36.0;
        }
        b.line(cx, l.y(ty), l.x(818.0), l.y(ty), l.s(2.0), PINK, 0.9);
        ty += 24.0;
        for line in b.wrap(&v.words.reset_text, l.px(13.0), false, dx1 - dx0 - l.s(84.0)) {
            if ty > 540.0 {
                break;
            }
            b.draw_text(cx, l.y(ty), &line, l.px(13.0), false, IVORY, 0.96);
            ty += 21.0;
        }
        b.text_right(l.x(818.0), l.y(574.0), "A / ENTER  YES     B / ESC  NO", l.px(12.0), true, LILAC, 1.0);
    }
}

/// Upgraded `new` renderer (GDI): the shared scene painted into the GDI DIB canvas.
fn paint_gdi(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if w < 64 || h < 36 {
        return None;
    }
    let mut b = GdiBackend::new(w, h, v.chinese)?;
    draw_card(v, w, h, &mut b);
    Some((w, h, b.finish()))
}

/// Pure-Rust `modern` renderer: the same shared scene, no GDI.
fn paint_rust(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if w < 64 || h < 36 {
        return None;
    }
    let mut b = RustCanvas::new(w, h);
    draw_card(v, w, h, &mut b);
    Some((w, h, b.finish()))
}

/// Compatibility wrapper for the picture tests (`new` rendering).
#[allow(dead_code)]
fn paint(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    paint_gdi(v, w, h)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    #[test]
    fn untested_tabs() {
        assert_eq!(untested_tab("shadow_soft_shadows"), 1);
        assert_eq!(untested_tab("rt_local_shadows"), 1);
        assert_eq!(untested_tab("water_quality"), 3);
        assert_eq!(untested_tab("texture_distance_hd_models"), 2);
        assert_eq!(untested_tab("object_detail_distance"), 2);
        assert_eq!(untested_tab("lighting_quality"), 0);
    }

    // The input store initializes once per process. Run the named test again
    // with its own controls file and known environment defaults.
    pub(in crate::settings) fn with_controls(ini: &[u8], check: impl FnOnce(&mut State, &std::path::Path)) {
        const CHILD: &str = "MOTHERCORE_TEST_F10_CONTROLS_CHILD";
        let thread = std::thread::current();
        let test = thread.name().expect("named test");
        let name = test.rsplit("::").next().unwrap();
        let scratch = |pid| std::env::temp_dir().join(format!("mothercore-{name}-{pid}"));
        if std::env::var_os(CHILD).is_none() {
            let dir = scratch(std::process::id());
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("controls.ini");
            std::fs::write(&path, ini).unwrap();
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", test, "--nocapture"])
                .env(CHILD, std::process::id().to_string())
                .env("MOTHERCORE_CONTROLS_INI", &path)
                .env("MOTHERCORE_MOUSE_SENS", "0.75")
                .env("MOTHERCORE_MOUSE_INVERT_Y", "1")
                .env("MOTHERCORE_WHEEL_SCROLL_INVERT", "1")
                .env("MOTHERCORE_VEHICLE_AUTO_CENTER", "0")
                .output().unwrap();
            let _ = std::fs::remove_dir_all(dir);
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"));
            return;
        }
        let parent: u32 = std::env::var(CHILD).unwrap().parse().unwrap();
        let path = scratch(parent).join("controls.ini");
        assert_eq!(mouse::controls_path(), path);
        let mut s = State {
            path: path.with_extension("settings.ini"),
            file: super::super::file::File::parse(""),
            opts: Vec::new(), menu: menu::Menu::default(), manager: None, live: false, applied: false,
        };
        check(&mut s, &path);
    }

    #[test]
    fn f10_controls_survive_a_key_rebind() {
        use super::super::extra::{STARTS, selection, start};
        let untouched = "; Caméra\r\nfocus = F\r\n";
        let ini = format!("{untouched}profile = custom\r\njump = E\r\nsensitivity = 1.48\r\ninvert_y = off\r\nwheel_invert = off\r\nvehicle_auto_center = on\r\n");
        let mut bytes = vec![0xff, 0xfe];
        bytes.extend(ini.encode_utf16().flat_map(u16::to_le_bytes));
        with_controls(&bytes, |s, path| {
            let sens = start("sensitivity").unwrap();
            let before = selection(s, sens);
            assert_eq!(before.custom, Some(1.48));
            assert_eq!(STARTS[sens].values[before.index].0, "1.5");
            assert!(!before.selected(before.index));
            set_to(s, Item::Start(sens), before.index);
            assert_eq!(mouse::look_sensitivity(), 1.5);
            assert!(selection(s, sens).selected(before.index));
            let one = STARTS[sens].values.iter().position(|&(v, _)| v == "1").unwrap();
            set_to(s, Item::Start(sens), one);
            assert_eq!(mouse::look_sensitivity(), 1.0);
            assert!(selection(s, sens).selected(one));
            // The first F10 save converts the UTF-16 fixture to UTF-8.
            assert!(std::fs::read_to_string(path).unwrap().starts_with(untouched));
            for key in ["invert_y", "wheel_invert", "vehicle_auto_center"] {
                assert!(selection(s, start(key).unwrap()).selected(0), "{key} from controls.ini");
            }
            for (key, value) in [("sensitivity", "2"), ("invert_y", "1"), ("wheel_invert", "1"), ("vehicle_auto_center", "auto")] {
                let i = start(key).unwrap();
                let choice = STARTS[i].values.iter().position(|&(v, _)| v == value).unwrap();
                set_to(s, Item::Start(i), choice);
                assert!(selection(s, i).selected(choice), "{key}");
            }
            mouse::rebind_control("jump", b'Q').unwrap();
            let after = std::fs::read_to_string(path).unwrap();
            assert!(after.starts_with(untouched));
            for line in ["jump = Q", "sensitivity = 2.00", "invert_y = 1", "wheel_invert = 1", "vehicle_auto_center = auto"] {
                assert!(after.lines().any(|l| l == line), "{line} missing from {after}");
            }
        });
    }

    #[test]
    fn f10_reads_effective_values_and_updates_the_first_key_after_a_bom() {
        use super::super::extra::{STARTS, selection, start};
        let ini = "\u{FEFF}sensitivity = 2\r\nprofile = custom\r\ninvert_y = 1\r\nINVERT_Y = 0\r\nwheel_invert = 0\r\nwheel_invert =\r\n";
        with_controls(ini.as_bytes(), |s, path| {
            for (key, value) in [("sensitivity", "2"), ("invert_y", "0"), ("wheel_invert", "0"), ("vehicle_auto_center", "0")] {
                let i = start(key).unwrap();
                let choice = STARTS[i].values.iter().position(|&(v, _)| v == value).unwrap();
                assert!(selection(s, i).selected(choice), "{key}");
            }
            let i = start("sensitivity").unwrap();
            let choice = STARTS[i].values.iter().position(|&(v, _)| v == "3").unwrap();
            set_to(s, Item::Start(i), choice);
            let saved = std::fs::read_to_string(path).unwrap();
            assert_eq!(saved.lines().next(), Some("\u{FEFF}sensitivity = 3.00"));
            assert_eq!(saved.matches("sensitivity =").count(), 1);
        });
    }

    #[test]
    fn f10_can_override_all_four_environment_defaults() {
        use super::super::extra::{STARTS, selection, start};
        with_controls(b"profile = custom\r\njump = E\r\n", |s, path| {
            for (key, initial, edit, saved) in [
                ("sensitivity", "0.75", "2", "2.00"),
                ("invert_y", "1", "0", "0"),
                ("wheel_invert", "1", "0", "0"),
                ("vehicle_auto_center", "0", "auto", "auto"),
            ] {
                let i = start(key).unwrap();
                let values = STARTS[i].values;
                let index = |value: &str| values.iter().position(|&(v, _)| v == value).unwrap();
                assert_eq!(values_of(s, &Item::Start(i)), Some((values.len(), index(initial))), "{key}");
                set_to(s, Item::Start(i), index(edit));
                assert!(selection(s, i).selected(index(edit)), "{key}");
                let text = std::fs::read_to_string(path).unwrap();
                let line = format!("{key} = {saved}");
                assert!(text.lines().any(|l| l == line), "{line} missing from {text}");
            }
        });
    }

    #[test]
    fn the_display_tab_has_the_weather_fix_row_and_it_is_an_option() {
        let display = LAYOUT.iter().find(|(tab, _)| *tab == "look.tab.display").expect("display tab");
        let section = display.1.iter().find(|(title, _)| *title == "look.section.weather").map(|(_, keys)| *keys);
        assert_eq!(section, Some(&["weather_fix"][..]));
        assert!(mothercore_game::settings::SETTINGS.iter().any(|s| s.key == "weather_fix"), "weather_fix is no option");
        // Its strings are in the catalog (every locale has every English key: `mothercore_core::i18n`).
        for key in ["look.section.weather", "setting.weather_fix.label", "setting.weather_fix.about"] {
            assert_ne!(mothercore_core::i18n::text(key), key, "{key} has no text");
        }
    }

    #[test]
    fn the_display_tab_has_the_hdr_and_screen_effect_rows_and_each_is_an_option() {
        let display = LAYOUT.iter().find(|(tab, _)| *tab == "look.tab.display").expect("display tab");
        let section = |title: &str| display.1.iter().find(|(t, _)| *t == title).map(|(_, keys)| *keys);
        assert_eq!(section("look.section.hdr"), Some(&["hdr", "hdr_paper_white", "hdr_peak_nits"][..]));
        assert_eq!(section("look.section.effects"), Some(&["vignette", "film_grain", "lens_flares"][..]));
        for key in ["hdr", "hdr_paper_white", "hdr_peak_nits", "vignette", "film_grain", "lens_flares", "motion_blur"] {
            assert!(mothercore_game::settings::SETTINGS.iter().any(|s| s.key == key), "{key} is no option");
            assert!(
                LAYOUT.iter().flat_map(|(_, sections)| sections.iter()).any(|(_, keys)| keys.contains(&key)),
                "{key} has no row"
            );
        }
    }

    #[test]
    fn controls_tab_includes_keyboard_driving_toggle() {
        let controls = LAYOUT
            .iter()
            .find(|(tab, _)| *tab == "look.tab.controls")
            .expect("controls tab");
        assert!(
            controls
                .1
                .iter()
                .any(|(_, items)| items.contains(&"*keyboard_driving"))
        );
    }

    fn row(label: &str, control: Control) -> Line {
        Line::Row {
            label: label.into(),
            value: "b".into(),
            values: vec!["a".into(), "b".into()],
            control,
            dim: false,
            pending: true,
        }
    }

    fn sample(ask_reset: bool) -> View {
        let lines = vec![Line::Heading("H".into()), row("one", Control::Choice), row("two", Control::Switch(true))];
        View {
            layout: ListLayout::new(&lines, 1, 0.0),
            chinese: false,
            title: "MOTHERCORE SETTINGS".into(),
            playtime: Some("Session 0:15   Total 2:30".into()),
            badge_profile: "SERIES X".into(),
            badge_gate: "PARITY".into(),
            badge_gate_ok: true,
            badge_overlay: "MEDIUM OVERLAY".into(),
            badge_style: "NEW".into(),
            badge_next: Some("NEXT START: PERFORMANCE".into()),
            tabs: (0..7).map(|i| format!("TAB NUMBER {i}")).collect(),
            tab: 5,
            lines,
            picked: 1,
            help_title: "T".into(),
            help_text: "some help text that wraps".into(),
            options: vec![("a".into(), true), ("b".into(), false)],
            choosing: None,
            notes: vec!["note\tplain".into()],
            foot_note: Some("pending".into()),
            pad: false,
            ask_reset,
            see: 20,
            text: 1.0,
            words: Words {
                options: "Options".into(),
                buttons: [('Y', "RESET ALL"), ('X', "RESET"), ('T', "TAB"), ('A', "SELECT"), ('B', "BACK")].map(|(k, w)| (w.to_owned(), k)),
                reset_title: "RESET?".into(),
                reset_text: "text".into(),
                yes: "YES".into(),
                no: "NO".into(),
            },
        }
    }

    #[test]
    fn moving_up_from_the_bottom_moves_the_highlight_inside_the_list() {
        use crate::settings::{Opt, SETTINGS, file};
        let mut state = State {
            path: Default::default(),
            file: file::File::parse(""),
            opts: SETTINGS.iter().map(|def| Opt {
                def, wanted: None, running: None, queued: None, title: None, env: None,
            }).collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        // Up on the first option of the long Advanced tab wraps to the last one.
        state.menu.look.tab = 4;
        act_on(&mut state, UP);
        let last = view(&mut state);
        assert_eq!(last.layout.bounds[last.picked].1 - last.layout.scroll, LIST_BOTTOM);
        act_on(&mut state, UP);
        let up = view(&mut state);
        assert!(up.picked < last.picked);
        assert_eq!(up.layout.scroll, last.layout.scroll);
        assert!(up.layout.bounds[up.picked].1 - up.layout.scroll < LIST_BOTTOM);

        act_on(&mut state, NEXT_PAGE);
        assert_eq!(view(&mut state).layout.scroll, 0.0);
        act_on(&mut state, PREV_PAGE);
        let back = view(&mut state);
        assert_eq!((back.picked, back.layout.scroll), (up.picked, up.layout.scroll));
    }

    #[test]
    fn scrolling_up_keeps_the_heading_with_its_first_row() {
        let mut lines = vec![row("option", Control::Choice); 60];
        lines[9] = Line::Heading("section".into());
        let bottom = ListLayout::new(&lines, 59, 0.0);
        let up = ListLayout::new(&lines, 10, bottom.scroll);
        assert_eq!(up.bounds[9].0 - up.scroll, LIST_TOP);
        let short = ListLayout::new(&lines[..3], 2, up.scroll);
        assert_eq!(short.scroll, 0.0);
    }

    #[test]
    fn paints() {
        for ask in [false, true] {
            for draw in [paint_gdi as fn(&View, u32, u32) -> Option<(u32, u32, Vec<[u8; 4]>)>, paint_rust] {
                let (w, h, px) = draw(&sample(ask), 1280, 720).expect("painted");
                assert_eq!(px.len(), (w * h) as usize);
                assert!(px.iter().any(|p| p[3] == 255));
                assert!(px.iter().any(|p| p[3] > 100 && p[3] < 255));
                assert_eq!(px[0], [0, 0, 0, 0], "outside the centered card is transparent");
            }
        }
    }

    #[test]
    fn centered_card_is_sixty_percent_wide_and_modern_matches_the_new_scene() {
        for draw in [paint_gdi as fn(&View, u32, u32) -> Option<(u32, u32, Vec<[u8; 4]>)>, paint_rust] {
            let (w, _, px) = draw(&sample(false), 1920, 1080).expect("painted");
            // 60% card: x = 384..1536, centered in the middle of the screen.
            assert_eq!(px[0], [0, 0, 0, 0]);
            assert_eq!(px[(540 * w) as usize], [0, 0, 0, 0]);
            assert!(px[(120 * w + 400) as usize][3] > 100);
            assert!(px[(900 * w + 1500) as usize][3] > 0);
        }
        let (w, _, gdi) = paint_gdi(&sample(false), 1920, 1080).unwrap();
        let (_, _, rust) = paint_rust(&sample(false), 1920, 1080).unwrap();
        assert_eq!(gdi.len(), rust.len());
        for (x, y) in [(400usize, 120usize), (960, 540), (1500, 900)] {
            assert!(gdi[(y * w as usize + x)][3] > 0 && rust[(y * w as usize + x)][3] > 0);
        }
    }

    #[test]
    fn centered_card_scales_directly_in_native_output_pixels() {
        let hd = CardLayout::of(1920, 1080, 1.0);
        let qhd = CardLayout::of(2560, 1440, 1.0);
        assert!((hd.s(REF_W) - 1152.0).abs() < 0.01, "60% of 1920 is 1152 px");
        assert!((qhd.s(REF_W) - 1536.0).abs() < 0.01, "60% of 2560 is 1536 px");
        assert!((qhd.k / hd.k - 4.0 / 3.0).abs() < 0.01, "layout scales with output pixels");
        for draw in [paint_gdi as fn(&View, u32, u32) -> Option<(u32, u32, Vec<[u8; 4]>)>, paint_rust] {
            let (w, h, px) = draw(&sample(false), 2560, 1440).expect("painted");
            assert_eq!((w, h), (2560, 1440));
            // The 1536 px card is centered at x = 512..2048; pixels outside stay transparent.
            assert_eq!(px[0], [0, 0, 0, 0]);
            assert_eq!(px[(720 * w + 480) as usize][3], 0);
            assert_eq!(px[(720 * w + 2080) as usize][3], 0);
            assert!(px[(180 * w + 540) as usize][3] > 100);
            assert!(px[(1260 * w + 2020) as usize][3] > 0);
        }
    }

    #[test]
    fn all_three_renderers_paint_the_shared_view() {
        for draw in [
            paint_old as fn(&View, u32, u32) -> Option<(u32, u32, Vec<[u8; 4]>)>,
            paint_gdi,
            paint_rust,
        ] {
            let (w, h, px) = draw(&sample(false), 1280, 720).expect("painted");
            assert_eq!((w, h), (1280, 720));
            assert_eq!(px.len(), (w * h) as usize);
            assert!(px.iter().any(|p| p[3] > 0));
        }
    }

    #[test]
    fn header_badges_show_active_profile_and_label_next_start() {
        use mothercore_gpu::profile::Profile;
        let (profile, gate, gate_ok, next) = profile_badges(Profile::Ps5Pro, false, "performance", true);
        assert_eq!(profile, "PS5 PRO");
        assert_eq!(gate, "PARITY");
        assert!(gate_ok);
        assert_eq!(next.as_deref(), Some("NEXT START: PERFORMANCE · NON-PARITY"));

        let (profile, gate, gate_ok, next) = profile_badges(Profile::Performance, true, "performance", true);
        assert_eq!(profile, "PERFORMANCE");
        assert_eq!(gate, "NON-PARITY");
        assert!(!gate_ok);
        assert_eq!(next, None);

        let (profile, gate, gate_ok, next) = profile_badges(Profile::SeriesX, false, "series-x", false);
        assert_eq!((profile.as_str(), gate.as_str(), gate_ok), ("SERIES X", "PARITY", true));
        assert_eq!(next, None);
    }

    #[test]
    fn render_size_label_names_internal_resolution() {
        assert_eq!(
            render_size_suffix(2560, 1440, 1280, 720, 0.5),
            " · Internal render: 1280 × 720 (50% of 2560 × 1440)"
        );
    }

    #[test]
    fn performance_panels_have_one_overlay_style_row_in_every_layout() {
        for layout in [LAYOUT, NAV_LAYOUT] {
            let keys: Vec<&str> = layout
                .iter()
                .flat_map(|(_, sections)| sections.iter())
                .flat_map(|(_, keys)| keys.iter().copied())
                .collect();
            assert!(!keys.contains(&"+panel_shown"), "duplicate Panel shown row remains");
            assert_eq!(keys.iter().filter(|&&k| k == "+overlay_style").count(), 1);
            assert_eq!(keys.iter().filter(|&&k| k == "+perf_overlay").count(), 1);
        }
    }

    /// A picture of the look in `MOTHERCORE_MENU_SHOT` (a .ppm file), to compare with Darner's.
    #[test]
    #[ignore = "writes a picture; run with MOTHERCORE_MENU_SHOT"]
    fn look_picture() {
        let Some(path) = std::env::var_os("MOTHERCORE_MENU_SHOT") else { return };
        let (w, h, px) = paint(&sample(false), 1920, 1080).unwrap();
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in px {
            ppm.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, ppm).unwrap();
    }
}
