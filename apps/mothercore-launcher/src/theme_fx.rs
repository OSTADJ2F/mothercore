//! Mothercore Abyssal Cyan minimal visual assets and custom painted controls.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, pos2, vec2};

pub const HERO_W: usize = 960;
pub const HERO_H: usize = 540;
pub const LOGO_W: usize = 64;
pub const LOGO_H: usize = 64;
pub const ICON_W: usize = 32;
pub const ICON_H: usize = 32;

const HERO_RGBA: &[u8] = include_bytes!("../assets/hero_banner.rgba");
const LOGO_RGBA: &[u8] = include_bytes!("../assets/logo_64.rgba");
const ICON_RGBA: &[u8] = include_bytes!("../assets/logo_32.rgba");

pub const CYAN_SOFT: Color32 = Color32::from_rgb(125, 211, 252);
pub const EMERALD: Color32 = Color32::from_rgb(52, 211, 153);
pub const CORAL: Color32 = Color32::from_rgb(239, 98, 86);
pub const AMBER: Color32 = Color32::from_rgb(245, 196, 66);

/// `s` cut to fit `max_w` in `font`, with an ellipsis where it was cut.
pub fn fit_text(ui: &egui::Ui, s: &str, font: &FontId, max_w: f32) -> String {
    let width = |t: &str| ui.fonts_mut(|f| f.layout_no_wrap(t.to_owned(), font.clone(), Color32::WHITE).size().x);
    if width(s) <= max_w {
        return s.to_owned();
    }
    let mut kept: Vec<char> = s.chars().collect();
    while kept.pop().is_some() {
        let cut = format!("{}…", kept.iter().collect::<String>().trim_end());
        if width(&cut) <= max_w {
            return cut;
        }
    }
    "…".to_owned()
}

/// Embedded 32x32 Mothercore logo for the native window icon.
pub fn window_icon() -> egui::IconData {
    egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: ICON_W as u32,
        height: ICON_H as u32,
    }
}

/// GPU-uploaded launcher textures, created once on the first frame.
pub struct Textures {
    pub hero: TextureHandle,
    pub logo: TextureHandle,
}

impl Textures {
    pub fn load(ctx: &egui::Context) -> Self {
        let hero_img = egui::ColorImage::from_rgba_unmultiplied([HERO_W, HERO_H], HERO_RGBA);
        let logo_img = egui::ColorImage::from_rgba_unmultiplied([LOGO_W, LOGO_H], LOGO_RGBA);
        Self {
            hero: ctx.load_texture("mc_hero_abyssal", hero_img, TextureOptions::LINEAR),
            logo: ctx.load_texture("mc_logo", logo_img, TextureOptions::LINEAR),
        }
    }
}

/// Action returned from the Abyssal Cyan home canvas.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HomeAction {
    None,
    Play,
    OpenMemory,
    Fix,
}

/// Draws the Mothercore emblem in the thin icon rail with a clean status dot.
pub fn paint_rail_logo(ui: &mut egui::Ui, logo: &TextureHandle, center: Pos2, size: f32, ready: bool) {
    let p = ui.painter();
    let r = Rect::from_center_size(center, vec2(size, size));
    p.rect_filled(r, CornerRadius::same(9), Color32::from_rgb(10, 15, 22));
    p.image(logo.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    p.rect_stroke(r, CornerRadius::same(9), Stroke::new(1.0, Color32::from_rgba_unmultiplied(125, 211, 252, 42)), StrokeKind::Inside);

    let dot_pos = pos2(r.right() - 2.0, r.bottom() - 2.0);
    p.circle_filled(dot_pos, 5.5, Color32::from_rgb(8, 12, 17));
    p.circle_filled(dot_pos, 3.6, if ready { EMERALD } else { CORAL });
}

/// Minimal frosted-glass pill PLAY / END GAME button matching the Abyssal Cyan concept.
pub fn paint_play_pill(ui: &mut egui::Ui, rect: Rect, label: &str, ending: bool, enabled: bool, id_salt: &str) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, ui.scope_id().with(id_salt), sense);
    let p = ui.painter();
    let rad = CornerRadius::same((rect.height() * 0.5) as u8);

    let (fill, stroke, text_col, circle_col, tri_col) = if !enabled {
        (
            Color32::from_rgba_unmultiplied(18, 26, 36, 170),
            Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            Color32::from_rgb(104, 122, 140),
            Color32::from_rgb(64, 78, 92),
            Color32::from_rgb(16, 22, 30),
        )
    } else if ending {
        let fill = if resp.hovered() {
            Color32::from_rgba_unmultiplied(239, 98, 86, 62)
        } else {
            Color32::from_rgba_unmultiplied(239, 98, 86, 38)
        };
        (
            fill,
            Color32::from_rgba_unmultiplied(239, 98, 86, 155),
            Color32::WHITE,
            CORAL,
            Color32::WHITE,
        )
    } else {
        let fill = if resp.is_pointer_button_down_on() {
            Color32::from_rgba_unmultiplied(56, 189, 248, 72)
        } else if resp.hovered() {
            Color32::from_rgba_unmultiplied(56, 189, 248, 54)
        } else {
            Color32::from_rgba_unmultiplied(56, 189, 248, 34)
        };
        let stroke = if resp.hovered() {
            Color32::from_rgba_unmultiplied(125, 211, 252, 165)
        } else {
            Color32::from_rgba_unmultiplied(125, 211, 252, 95)
        };
        (fill, stroke, Color32::WHITE, Color32::WHITE, Color32::from_rgb(8, 14, 22))
    };

    p.rect_filled(rect, rad, fill);
    p.rect_stroke(rect, rad, Stroke::new(1.0, stroke), StrokeKind::Inside);

    let cy = rect.center().y;
    let font = FontId::new(12.5, FontFamily::Name("semibold".into()));
    let tracked = label.to_uppercase().chars().map(|ch| ch.to_string()).collect::<Vec<_>>().join(" ");
    let text_w = ui.fonts_mut(|f| f.layout_no_wrap(tracked.clone(), font.clone(), text_col).size().x);
    let content_w = 18.0 + 10.0 + text_w;
    let start_x = rect.center().x - content_w * 0.5;
    let icon_cx = start_x + 9.0;
    p.circle_filled(pos2(icon_cx, cy), 9.0, circle_col);

    if ending {
        p.rect_filled(Rect::from_center_size(pos2(icon_cx, cy), vec2(6.5, 6.5)), CornerRadius::same(1), tri_col);
    } else {
        let tri = vec![
            pos2(icon_cx - 2.2, cy - 4.0),
            pos2(icon_cx + 4.2, cy),
            pos2(icon_cx - 2.2, cy + 4.0),
        ];
        p.add(Shape::convex_polygon(tri, tri_col, Stroke::NONE));
    }

    p.text(pos2(icon_cx + 19.0, cy), Align2::LEFT_CENTER, tracked, font, text_col);

    resp
}

/// Paints the full-bleed Abyssal Cyan cinematic home canvas.
#[allow(clippy::too_many_arguments)]
pub fn paint_abyssal_home(
    ui: &mut egui::Ui,
    tex: &Textures,
    version: &str,
    gpu_short: &str,
    console_label: &str,
    nv_heap_mb: Option<u32>,
    has_nvidia: bool,
    play_label: &str,
    play_tip: &str,
    ending: bool,
    can_play: bool,
    missing: Option<&str>,
    missing_tip: &str,
) -> HomeAction {
    let w = ui.available_width();
    let h = 430.0_f32;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter_at(rect);
    let rad = CornerRadius::same(14);

    // Base fill + cover-cropped key art.
    p.rect_filled(rect, rad, Color32::from_rgb(6, 9, 13));
    let tex_aspect = HERO_W as f32 / HERO_H as f32;
    let box_aspect = w / h;
    let uv = if box_aspect > tex_aspect {
        let vis = tex_aspect / box_aspect;
        let pad = (1.0 - vis) * 0.5;
        Rect::from_min_max(pos2(0.0, pad), pos2(1.0, 1.0 - pad))
    } else {
        let vis = box_aspect / tex_aspect;
        let pad = (1.0 - vis) * 0.35;
        Rect::from_min_max(pos2(pad, 0.0), pos2((pad + vis).min(1.0), 1.0))
    };
    p.image(tex.hero.id(), rect, uv, Color32::from_rgba_unmultiplied(255, 255, 255, 238));

    // Smooth dark horizontal vignette for crisp typography on the right half.
    let bands = 16;
    for i in 0..bands {
        let t0 = i as f32 / bands as f32;
        let t1 = (i + 1) as f32 / bands as f32;
        let alpha = if t0 < 0.32 {
            ((0.32 - t0) / 0.32 * 90.0) as u8
        } else {
            let k = ((t0 - 0.32) / 0.68).powf(1.35);
            (k * 228.0) as u8
        };
        let x0 = rect.left() + w * t0;
        let x1 = rect.left() + w * t1 + 1.0;
        p.rect_filled(
            Rect::from_min_max(pos2(x0, rect.top()), pos2(x1.min(rect.right()), rect.bottom())),
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(6, 10, 15, alpha),
        );
    }

    // Subtle bottom fade for the status chips and play pill.
    for i in 0..8 {
        let f0 = i as f32 / 8.0;
        let f1 = (i + 1) as f32 / 8.0;
        let y0 = rect.bottom() - 120.0 * (1.0 - f0);
        let y1 = rect.bottom() - 120.0 * (1.0 - f1) + 1.0;
        let alpha = (f1 * f1 * 185.0) as u8;
        p.rect_filled(
            Rect::from_min_max(pos2(rect.left(), y0), pos2(rect.right(), y1.min(rect.bottom()))),
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(6, 10, 15, alpha),
        );
    }

    // Refined right-aligned display wordmark.
    let title_x = rect.right() - 40.0;
    let title_y = rect.center().y - 12.0;
    let title_font = FontId::new(40.0, FontFamily::Name("cond".into()));
    let wordmark = "M O T H E R C O R E";
    p.text(pos2(title_x, title_y + 2.0), Align2::RIGHT_CENTER, wordmark, title_font.clone(), Color32::from_rgba_unmultiplied(0, 0, 0, 150));
    p.text(pos2(title_x, title_y), Align2::RIGHT_CENTER, wordmark, title_font, Color32::from_rgb(232, 244, 252));

    let sub_text = format!("S E R I E S  X  C O M P A T I B I L I T Y  L A Y E R   ·   V {version}");
    p.text(
        pos2(title_x, title_y + 30.0),
        Align2::RIGHT_CENTER,
        sub_text,
        FontId::new(10.0, FontFamily::Proportional),
        Color32::from_rgba_unmultiplied(186, 212, 232, 145),
    );

    // Bottom-left frosted status chips (NVIDIA Heap clickable -> Memory section, plus GPU/Console or Fix setup).
    let mut action = HomeAction::None;
    let chip_y = rect.bottom() - 36.0;
    let mut chip_x = rect.left() + 26.0;
    let chip_font = FontId::new(10.5, FontFamily::Name("semibold".into()));

    if has_nvidia {
        let (heap_txt, dot_col) = match nv_heap_mb {
            Some(mb) if mb >= 1024 => (format!("NVIDIA HEAP  ·  {mb} MB"), EMERALD),
            Some(mb) => (format!("NVIDIA HEAP  ·  {mb} MB (LOW)"), AMBER),
            None => ("NVIDIA HEAP  ·  CONFIGURE".to_owned(), CYAN_SOFT),
        };
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(heap_txt.clone(), chip_font.clone(), Color32::WHITE).size().x);
        let chip_r = Rect::from_min_size(pos2(chip_x, chip_y - 14.0), vec2(tw + 34.0, 28.0));
        let resp = ui.interact(chip_r, ui.scope_id().with("home_heap_chip"), Sense::click()).on_hover_text("Open Quality -> Card Memory -> NVIDIA Inspector Shader Heap");
        p.rect_filled(
            chip_r,
            CornerRadius::same(14),
            if resp.hovered() {
                Color32::from_rgba_unmultiplied(20, 34, 48, 220)
            } else {
                Color32::from_rgba_unmultiplied(10, 15, 22, 185)
            },
        );
        p.rect_stroke(
            chip_r,
            CornerRadius::same(14),
            Stroke::new(1.0, if resp.hovered() { Color32::from_rgba_unmultiplied(125, 211, 252, 110) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 30) }),
            StrokeKind::Inside,
        );
        p.circle_filled(pos2(chip_r.left() + 13.0, chip_y), 3.2, dot_col);
        p.text(pos2(chip_r.left() + 23.0, chip_y), Align2::LEFT_CENTER, heap_txt, chip_font.clone(), Color32::from_rgb(208, 224, 238));
        if resp.clicked() {
            action = HomeAction::OpenMemory;
        }
        chip_x = chip_r.right() + 10.0;
    }

    let play_w = 148.0_f32;
    let play_r = Rect::from_min_size(pos2(rect.right() - 32.0 - play_w, rect.bottom() - 56.0), vec2(play_w, 40.0));

    if let Some(miss) = missing {
        let max_w = (play_r.left() - 16.0 - chip_x - 36.0).max(80.0);
        let label = fit_text(ui, miss, &chip_font, max_w);
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), chip_font.clone(), Color32::WHITE).size().x);
        let fix_r = Rect::from_min_size(pos2(chip_x, chip_y - 14.0), vec2(tw + 34.0, 28.0));
        let resp = ui
            .interact(fix_r, ui.scope_id().with("home_fix_chip"), Sense::click())
            .on_hover_text(format!("{miss}\n{missing_tip}"))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        p.rect_filled(
            fix_r,
            CornerRadius::same(14),
            if resp.hovered() {
                Color32::from_rgba_unmultiplied(239, 98, 86, 56)
            } else {
                Color32::from_rgba_unmultiplied(239, 98, 86, 30)
            },
        );
        p.rect_stroke(fix_r, CornerRadius::same(14), Stroke::new(1.0, Color32::from_rgba_unmultiplied(239, 98, 86, 130)), StrokeKind::Inside);
        p.circle_filled(pos2(fix_r.left() + 13.0, chip_y), 3.2, CORAL);
        p.text(pos2(fix_r.left() + 23.0, chip_y), Align2::LEFT_CENTER, label, chip_font, Color32::from_rgb(245, 224, 220));
        if resp.clicked() {
            action = HomeAction::Fix;
        }
    } else {
        let hw_txt = format!("{gpu_short}  ·  {}", console_label.to_uppercase());
        let hw_w = ui.fonts_mut(|f| f.layout_no_wrap(hw_txt.clone(), chip_font.clone(), Color32::WHITE).size().x);
        let hw_r = Rect::from_min_size(pos2(chip_x, chip_y - 14.0), vec2(hw_w + 24.0, 28.0));
        p.rect_filled(hw_r, CornerRadius::same(14), Color32::from_rgba_unmultiplied(10, 15, 22, 175));
        p.rect_stroke(hw_r, CornerRadius::same(14), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)), StrokeKind::Inside);
        p.text(hw_r.center(), Align2::CENTER_CENTER, hw_txt, chip_font, Color32::from_rgba_unmultiplied(186, 208, 226, 210));
    }

    // Bottom-right frosted-glass PLAY pill.
    if paint_play_pill(ui, play_r, play_label, ending, can_play, "home_play_pill").on_hover_text(play_tip).clicked() {
        action = HomeAction::Play;
    }

    // Crisp outer hairline.
    p.rect_stroke(rect, rad, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)), StrokeKind::Inside);
    ui.add_space(12.0);
    action
}
