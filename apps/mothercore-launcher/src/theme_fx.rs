//! Mothercore Cyber-Glass visual assets, textures, and refined 60 FPS animations.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, pos2, vec2};

pub const HERO_W: usize = 720;
pub const HERO_H: usize = 380;
pub const PROMO_W: usize = 360;
pub const PROMO_H: usize = 190;
pub const LOGO_W: usize = 64;
pub const LOGO_H: usize = 64;
pub const ICON_W: usize = 32;
pub const ICON_H: usize = 32;

const HERO_RGBA: &[u8] = include_bytes!("../assets/hero_banner.rgba");
const PROMO_RGBA: &[u8] = include_bytes!("../assets/promo_card.rgba");
const LOGO_RGBA: &[u8] = include_bytes!("../assets/logo_64.rgba");
const ICON_RGBA: &[u8] = include_bytes!("../assets/logo_32.rgba");

pub const CYAN: Color32 = Color32::from_rgb(56, 232, 255);
pub const CORAL: Color32 = Color32::from_rgb(242, 108, 91);
pub const CORAL_HOVER: Color32 = Color32::from_rgb(255, 128, 110);
pub const CORAL_DOWN: Color32 = Color32::from_rgb(206, 82, 68);
pub const EMERALD: Color32 = Color32::from_rgb(52, 211, 153);
pub const GLASS_BG: Color32 = Color32::from_rgb(17, 26, 39);
pub const GLASS_BORDER: Color32 = Color32::from_rgb(36, 54, 74);
/// The neutral of a badge that is information, not a state (the green and cyan ones are states).
pub const SLATE: Color32 = Color32::from_rgb(170, 190, 212);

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
    pub promo: TextureHandle,
    pub logo: TextureHandle,
}

impl Textures {
    pub fn load(ctx: &egui::Context) -> Self {
        let hero_img = egui::ColorImage::from_rgba_unmultiplied([HERO_W, HERO_H], HERO_RGBA);
        let promo_img = egui::ColorImage::from_rgba_unmultiplied([PROMO_W, PROMO_H], PROMO_RGBA);
        let logo_img = egui::ColorImage::from_rgba_unmultiplied([LOGO_W, LOGO_H], LOGO_RGBA);
        Self {
            hero: ctx.load_texture("mc_hero", hero_img, TextureOptions::LINEAR),
            promo: ctx.load_texture("mc_promo", promo_img, TextureOptions::LINEAR),
            logo: ctx.load_texture("mc_logo", logo_img, TextureOptions::LINEAR),
        }
    }
}

fn cover_uv(rect: Rect, img_w: f32, img_h: f32, y_bias: f32) -> Rect {
    let target = (rect.width() / rect.height().max(1.0)).max(0.01);
    let src = img_w / img_h;
    if target > src {
        let h = src / target;
        let top = (1.0 - h) * y_bias;
        Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + h))
    } else {
        let w = target / src;
        let left = (1.0 - w) * 0.5;
        Rect::from_min_max(pos2(left, 0.0), pos2(left + w, 1.0))
    }
}

/// Draws the Mothercore emblem with a refined, subtle breathing cyan halo.
pub fn paint_logo_emblem(ui: &egui::Ui, tex: &TextureHandle, center: Pos2, size: f32, t: f64) {
    let p = ui.painter();
    let pulse = (t * 1.8).sin() as f32 * 0.5 + 0.5;
    p.circle_filled(center, size * 0.55 + pulse * 1.5, Color32::from_rgba_unmultiplied(56, 232, 255, (10.0 + pulse * 10.0) as u8));
    p.circle_stroke(center, size * 0.53, Stroke::new(1.0, Color32::from_rgba_unmultiplied(56, 232, 255, (42.0 + pulse * 36.0) as u8)));
    let rect = Rect::from_center_size(center, vec2(size, size));
    p.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// Draws a live pulsing status dot with a crisp expanding ring.
pub fn paint_pulse_dot(ui: &egui::Ui, center: Pos2, color: Color32, t: f64) {
    let p = ui.painter();
    let phase = ((t * 0.7) % 1.0) as f32;
    let ring_r = 3.5 + phase * 5.5;
    let alpha = ((1.0 - phase) * 95.0) as u8;
    p.circle_stroke(center, ring_r, Stroke::new(1.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)));
    p.circle_filled(center, 3.5, color);
}

/// Draws a sleek 2px animated divider line beneath the header.
pub fn paint_animated_stripe(ui: &egui::Ui, t: f64) {
    let rect = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, Color32::from_rgb(24, 38, 54));
    let w = rect.width();
    if w <= 1.0 {
        return;
    }
    let frac = ((t * 0.18) % 1.0) as f32;
    let beam_w = (w * 0.24).max(110.0);
    let cx = rect.left() - beam_w * 0.5 + frac * (w + beam_w);
    for i in 0..8 {
        let f = i as f32 / 8.0;
        let hw = beam_w * 0.5 * (1.0 - f * 0.84);
        let alpha = (20.0 + f * 26.0) as u8;
        let seg = Rect::from_min_max(
            pos2((cx - hw).max(rect.left()), rect.top()),
            pos2((cx + hw).min(rect.right()), rect.bottom()),
        );
        if seg.width() > 0.0 {
            p.rect_filled(seg, 0.0, Color32::from_rgba_unmultiplied(56, 232, 255, alpha));
        }
    }
}

/// Draws a clean, professional animated coral PLAY (or END GAME) button.
pub fn paint_play_button(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    sublabel: Option<&str>,
    ending: bool,
    enabled: bool,
    t: f64,
    id_salt: &str,
) -> egui::Response {
    let resp = ui.interact(rect, ui.scope_id().with(id_salt), if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let hover = enabled && resp.hovered();
    let down = enabled && resp.is_pointer_button_down_on();
    let pulse = (t * 2.2).sin() as f32 * 0.5 + 0.5;

    // Subtle outer glow
    if enabled && !ending {
        let glow_alpha = if hover { 34 + (pulse * 14.0) as u8 } else { 14 + (pulse * 12.0) as u8 };
        p.rect_filled(rect.expand(3.0), CornerRadius::same(9), Color32::from_rgba_unmultiplied(242, 108, 91, glow_alpha));
    }

    let fill = if !enabled {
        Color32::from_rgb(36, 46, 60)
    } else if ending {
        if down {
            Color32::from_rgb(48, 22, 26)
        } else if hover {
            Color32::from_rgb(66, 28, 34)
        } else {
            Color32::from_rgb(52, 22, 28)
        }
    } else if down {
        CORAL_DOWN
    } else if hover {
        CORAL_HOVER
    } else {
        CORAL
    };

    p.rect_filled(rect, CornerRadius::same(6), fill);

    // Subtle top bevel sheen
    if enabled && !ending {
        let hi = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + rect.height() * 0.44));
        p.rect_filled(hi, CornerRadius::same(6), Color32::from_rgba_unmultiplied(255, 255, 255, if hover { 24 } else { 14 }));
    }

    // Refined diagonal shimmer sweep every 4.2s
    if enabled && !ending {
        let cycle = (t % 4.2) as f32;
        if cycle < 0.75 {
            let frac = cycle / 0.75;
            let clip = p.with_clip_rect(rect);
            let x = rect.left() - 36.0 + frac * (rect.width() + 72.0);
            let skew = 16.0;
            let poly = vec![
                pos2(x - 12.0, rect.top()),
                pos2(x + 12.0, rect.top()),
                pos2(x + 12.0 - skew, rect.bottom()),
                pos2(x - 12.0 - skew, rect.bottom()),
            ];
            clip.add(Shape::convex_polygon(poly, Color32::from_rgba_unmultiplied(255, 255, 255, 34), Stroke::NONE));
        }
    }

    let border = if ending {
        Stroke::new(1.0, Color32::from_rgb(242, 92, 92))
    } else if enabled {
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 212, if hover { 130 } else { 72 }))
    } else {
        Stroke::new(1.0, GLASS_BORDER)
    };
    p.rect_stroke(rect, CornerRadius::same(6), border, StrokeKind::Inside);

    let text_color = if enabled { Color32::WHITE } else { Color32::from_rgb(120, 134, 152) };
    let font_main = FontId::new(18.0, FontFamily::Name("cond".into()));
    let font_sub = FontId::new(9.5, FontFamily::Name("semibold".into()));

    if let Some(sub) = sublabel {
        let left = rect.left() + 18.0;
        let cy = rect.center().y;
        if ending {
            p.rect_filled(Rect::from_center_size(pos2(left + 6.0, cy), vec2(11.0, 11.0)), CornerRadius::same(2), CORAL);
        } else {
            p.add(Shape::convex_polygon(
                vec![pos2(left, cy - 7.5), pos2(left + 12.5, cy), pos2(left, cy + 7.5)],
                text_color,
                Stroke::NONE,
            ));
        }
        p.text(pos2(left + 23.0, cy - 5.5), Align2::LEFT_CENTER, label, font_main, text_color);
        p.text(pos2(left + 23.0, cy + 8.5), Align2::LEFT_CENTER, sub, font_sub, Color32::from_rgba_unmultiplied(255, 255, 255, if enabled { 200 } else { 105 }));
    } else {
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font_main.clone(), text_color).size().x);
        let left = rect.center().x - (12.0 + 10.0 + tw) * 0.5;
        let cy = rect.center().y;
        if ending {
            p.rect_filled(Rect::from_center_size(pos2(left + 6.0, cy), vec2(10.0, 10.0)), CornerRadius::same(1), CORAL);
        } else {
            p.add(Shape::convex_polygon(
                vec![pos2(left, cy - 7.0), pos2(left + 12.0, cy), pos2(left, cy + 7.0)],
                text_color,
                Stroke::NONE,
            ));
        }
        p.text(pos2(left + 22.0, cy), Align2::LEFT_CENTER, label, font_main, text_color);
    }

    resp
}

pub enum HeroAction {
    None,
    Play,
    /// The note beside PLAY, which says what setup lacks, was clicked: it leads to the fix.
    Fix,
}

/// What the hero shows of PLAY (kept in step with the footer's PLAY by the caller).
pub struct HeroPlay<'a> {
    pub label: &'a str,
    /// The line under the label: "LAUNCH GAME", or "SETUP REQUIRED" while PLAY is off.
    pub sub: &'a str,
    pub ending: bool,
    pub enabled: bool,
    /// PLAY's tooltip: why it is off, or what it does.
    pub tip: &'a str,
    /// What setup lacks, shown beside PLAY as a note that leads to the fix; `None`: nothing.
    pub missing: Option<&'a str>,
    pub missing_tip: &'a str,
}

/// Draws the clean, aligned Mothercore Hero Banner at the top of the Game page.
pub fn paint_hero_banner(ui: &mut egui::Ui, tex: &Textures, version: &str, hw_line: &str, play: &HeroPlay, t: f64) -> HeroAction {
    let width = ui.available_width().max(360.0);
    let height = 224.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

    {
        let p = ui.painter();
        let clip = p.with_clip_rect(rect);

        // 1. Background hero artwork (cover-fit)
        let uv = cover_uv(rect, HERO_W as f32, HERO_H as f32, 0.44);
        clip.image(tex.hero.id(), rect, uv, Color32::WHITE);

        // 2. Subtle breathing reactor core aura
        let pulse = (t * 2.0).sin() as f32 * 0.5 + 0.5;
        let core_pos = pos2(rect.left() + rect.width() * 0.50, rect.top() + rect.height() * 0.48);
        clip.circle_filled(core_pos, 84.0 + pulse * 18.0, Color32::from_rgba_unmultiplied(56, 232, 255, (12.0 + pulse * 14.0) as u8));
        clip.circle_filled(core_pos, 40.0 + pulse * 10.0, Color32::from_rgba_unmultiplied(56, 232, 255, (18.0 + pulse * 20.0) as u8));

        // 3. Refined drifting micro-sparks
        for i in 0..14 {
            let seed = i as f64 * 1.618_033_9;
            let speed = 0.075 + (i % 4) as f64 * 0.02;
            let life = ((t * speed + seed) % 1.0) as f32;
            let base_x = (0.36 + (seed * 3.71).fract() as f32 * 0.62) * rect.width();
            let drift_x = ((t * 0.9 + seed * 3.5).sin() as f32) * 10.0;
            let x = rect.left() + (base_x + drift_x).clamp(8.0, rect.width() - 8.0);
            let y = rect.bottom() - life * rect.height();
            let fade = (life * std::f32::consts::PI).sin().clamp(0.0, 1.0);
            let is_coral = i % 4 == 0;
            let alpha = (fade * if is_coral { 130.0 } else { 155.0 }) as u8;
            let col = if is_coral {
                Color32::from_rgba_unmultiplied(242, 108, 91, alpha)
            } else {
                Color32::from_rgba_unmultiplied(56, 232, 255, alpha)
            };
            let r = 1.2 + (i % 2) as f32 * 0.5;
            clip.circle_filled(pos2(x, y), r, col);
        }

        // 4. Delicate holographic scanline
        let scan_y = rect.top() + (((t * 0.14) % 1.0) as f32) * rect.height();
        clip.hline(rect.x_range(), scan_y, Stroke::new(1.0, Color32::from_rgba_unmultiplied(56, 232, 255, 22)));

        // 5. Smooth 16-step left-to-right scrim + subtle bottom fade for crisp readability
        let steps = 16;
        let scrim_w = rect.width() * 0.70;
        for i in 0..steps {
            let f0 = i as f32 / steps as f32;
            let f1 = (i + 1) as f32 / steps as f32;
            let a = ((1.0 - f0).powf(1.65) * 228.0) as u8;
            clip.rect_filled(
                Rect::from_min_max(pos2(rect.left() + scrim_w * f0, rect.top()), pos2(rect.left() + scrim_w * f1, rect.bottom())),
                0.0,
                Color32::from_rgba_unmultiplied(10, 16, 25, a),
            );
        }
        clip.rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 48.0), rect.max),
            0.0,
            Color32::from_rgba_unmultiplied(10, 16, 25, 115),
        );

        // 6. Clean border & minimal corner ticks
        p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, GLASS_BORDER), StrokeKind::Inside);
        let tick = 10.0;
        let tick_stroke = Stroke::new(1.5, Color32::from_rgba_unmultiplied(56, 232, 255, (120.0 + pulse * 60.0) as u8));
        p.line_segment([pos2(rect.left() + 1.0, rect.top() + tick), pos2(rect.left() + 1.0, rect.top() + 1.0)], tick_stroke);
        p.line_segment([pos2(rect.left() + 1.0, rect.top() + 1.0), pos2(rect.left() + tick, rect.top() + 1.0)], tick_stroke);
        p.line_segment([pos2(rect.right() - 1.0, rect.bottom() - tick), pos2(rect.right() - 1.0, rect.bottom() - 1.0)], tick_stroke);
        p.line_segment([pos2(rect.right() - 1.0, rect.bottom() - 1.0), pos2(rect.right() - tick, rect.bottom() - 1.0)], tick_stroke);

        // 7. Crisp aligned typography stack
        let left_x = rect.left() + 26.0;
        let tag_text = "NATIVE DXIL  ·  HW RAY TRACING  ·  DLSS & FSR";
        let tag_font = FontId::new(9.5, FontFamily::Name("semibold".into()));
        let tag_w = ui.fonts_mut(|f| f.layout_no_wrap(tag_text.to_owned(), tag_font.clone(), CYAN).size().x) + 18.0;
        let tag_rect = Rect::from_min_size(pos2(left_x, rect.top() + 20.0), vec2(tag_w, 20.0));
        p.rect_filled(tag_rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(14, 26, 40, 215));
        p.rect_stroke(tag_rect, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgba_unmultiplied(56, 232, 255, 95)), StrokeKind::Inside);
        p.text(tag_rect.center(), Align2::CENTER_CENTER, tag_text, tag_font, CYAN);

        let title_font = FontId::new(26.0, FontFamily::Name("cond".into()));
        let brand_rect = p.text(pos2(left_x, rect.top() + 50.0), Align2::LEFT_TOP, "MOTHERCORE", title_font.clone(), Color32::WHITE);
        p.text(
            pos2(brand_rect.right() + 10.0, rect.top() + 55.0),
            Align2::LEFT_TOP,
            "// SYSTEM CORE",
            FontId::new(17.0, FontFamily::Name("cond".into())),
            Color32::from_rgba_unmultiplied(56, 232, 255, 210),
        );

        p.text(
            pos2(left_x, rect.top() + 84.0),
            Align2::LEFT_TOP,
            format!("Version {version}  ·  DirectX 12.X Native Runtime"),
            FontId::new(12.5, FontFamily::Name("semibold".into())),
            Color32::from_rgb(204, 222, 238),
        );
        clip.text(
            pos2(left_x, rect.top() + 104.0),
            Align2::LEFT_TOP,
            hw_line,
            FontId::new(11.5, FontFamily::Proportional),
            Color32::from_rgb(138, 166, 192),
        );
    }

    // 8. Uniform-height bottom action row (all buttons 42px tall, perfectly aligned)
    let mut action = HeroAction::None;
    let left_x = rect.left() + 26.0;
    let btn_h = 42.0;
    let btn_y = rect.bottom() - 20.0 - btn_h;
    let play_rect = Rect::from_min_size(pos2(left_x, btn_y), vec2(172.0, btn_h));
    if paint_play_button(ui, play_rect, play.label, Some(play.sub), play.ending, play.enabled, t, "hero_play").on_hover_text(play.tip).clicked() {
        action = HeroAction::Play;
    }

    // What setup lacks, as a note beside PLAY that leads to the fix. It takes the place of the
    // links to Display, Quality, Mods and Tools, which the pages on the left already are.
    if let Some(missing) = play.missing {
        let font = FontId::new(12.0, FontFamily::Name("semibold".into()));
        let note_x = play_rect.right() + 14.0;
        let text = fit_text(ui, missing, &font, (rect.right() - 20.0 - note_x - 54.0).max(60.0));
        let tw = ui.fonts_mut(|f| f.layout_no_wrap(text.clone(), font.clone(), Color32::WHITE).size().x);
        let r = Rect::from_min_size(pos2(note_x, btn_y + (btn_h - 32.0) * 0.5), vec2(tw + 54.0, 32.0));
        let resp = ui.interact(r, ui.scope_id().with("hero_fix"), Sense::click()).on_hover_text(play.missing_tip).on_hover_cursor(egui::CursorIcon::PointingHand);
        let hover = resp.hovered();
        let p = ui.painter();
        let bg = if hover { Color32::from_rgba_unmultiplied(28, 44, 64, 235) } else { Color32::from_rgba_unmultiplied(15, 24, 37, 215) };
        p.rect_filled(r, CornerRadius::same(6), bg);
        p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, if hover { CORAL } else { Color32::from_rgba_unmultiplied(242, 108, 91, 130) }), StrokeKind::Inside);
        p.circle_filled(pos2(r.left() + 14.0, r.center().y), 3.5, CORAL);
        p.text(pos2(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, text, font, Color32::from_rgb(226, 238, 248));
        paint_chevron(p, pos2(r.right() - 16.0, r.center().y), Color32::from_rgb(226, 238, 248));
        if resp.clicked() {
            action = HeroAction::Fix;
        }
    }

    ui.add_space(10.0);
    action
}

/// A small right-pointing chevron (drawn, not a glyph: no font need have it) at `center`.
pub fn paint_chevron(p: &egui::Painter, center: Pos2, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    p.line_segment([pos2(center.x - 2.5, center.y - 4.5), pos2(center.x + 2.0, center.y)], stroke);
    p.line_segment([pos2(center.x + 2.0, center.y), pos2(center.x - 2.5, center.y + 4.5)], stroke);
}

/// Draws the cleanly aligned two-column Engine + Hardware Telemetry strip beneath the hero.
pub fn paint_highlight_strip(
    ui: &mut egui::Ui,
    tex: &Textures,
    gpu_name: &str,
    specs_line: &str,
    dlss_ready: bool,
    t: f64,
) {
    let total_w = ui.available_width().max(360.0);
    let gap = 12.0;
    let card_w = (total_w - gap) * 0.5;
    let card_h = 110.0;
    let (row_rect, _) = ui.allocate_exact_size(vec2(total_w, card_h), Sense::hover());
    let p = ui.painter();
    let pulse = (t * 1.8).sin() as f32 * 0.5 + 0.5;

    // Left Card: Core Engine + Promo Artwork
    let left_rect = Rect::from_min_size(row_rect.min, vec2(card_w, card_h));
    p.rect_filled(left_rect, CornerRadius::same(8), GLASS_BG);
    let img_w = (card_w * 0.38).clamp(112.0, 160.0);
    let img_rect = Rect::from_min_size(left_rect.min + vec2(8.0, 8.0), vec2(img_w, card_h - 16.0));
    let img_clip = p.with_clip_rect(img_rect);
    img_clip.image(tex.promo.id(), img_rect, cover_uv(img_rect, PROMO_W as f32, PROMO_H as f32, 0.5), Color32::WHITE);
    img_clip.circle_filled(img_rect.center(), 20.0 + pulse * 6.0, Color32::from_rgba_unmultiplied(56, 232, 255, (10.0 + pulse * 14.0) as u8));
    p.rect_stroke(img_rect, CornerRadius::same(5), Stroke::new(1.0, Color32::from_rgba_unmultiplied(56, 232, 255, 55)), StrokeKind::Inside);

    let left_text_rect = Rect::from_min_max(pos2(img_rect.right() + 14.0, left_rect.top() + 8.0), pos2(left_rect.right() - 12.0, left_rect.bottom() - 8.0));
    let lclip = p.with_clip_rect(left_text_rect);
    let tx = left_text_rect.left();
    lclip.text(pos2(tx, left_text_rect.top() + 4.0), Align2::LEFT_TOP, "CORE ENGINE", FontId::new(10.0, FontFamily::Name("semibold".into())), CYAN);
    lclip.text(pos2(tx, left_text_rect.top() + 22.0), Align2::LEFT_TOP, "100% Native DXIL", FontId::new(14.0, FontFamily::Name("semibold".into())), Color32::WHITE);
    lclip.text(pos2(tx, left_text_rect.top() + 44.0), Align2::LEFT_TOP, "Auto RayQuery · Async FIFO", FontId::new(11.0, FontFamily::Proportional), Color32::from_rgb(154, 178, 202));
    lclip.text(pos2(tx, left_text_rect.top() + 64.0), Align2::LEFT_TOP, "AVX2 BCPack · Pipeline Hold", FontId::new(11.0, FontFamily::Proportional), Color32::from_rgb(122, 148, 174));
    p.rect_stroke(left_rect, CornerRadius::same(8), Stroke::new(1.0, GLASS_BORDER), StrokeKind::Inside);

    // Right Card: Live Hardware Telemetry
    let right_rect = Rect::from_min_size(pos2(left_rect.right() + gap, row_rect.top()), vec2(card_w, card_h));
    p.rect_filled(right_rect, CornerRadius::same(8), GLASS_BG);
    let right_inner = Rect::from_min_max(pos2(right_rect.left() + 16.0, right_rect.top() + 8.0), pos2(right_rect.right() - 14.0, right_rect.bottom() - 8.0));
    let rclip = p.with_clip_rect(right_inner);
    let rx = right_inner.left();
    rclip.text(pos2(rx, right_inner.top() + 4.0), Align2::LEFT_TOP, "SYSTEM HARDWARE", FontId::new(10.0, FontFamily::Name("semibold".into())), CYAN);
    rclip.text(pos2(rx, right_inner.top() + 22.0), Align2::LEFT_TOP, gpu_name, FontId::new(14.0, FontFamily::Name("semibold".into())), Color32::WHITE);
    rclip.text(pos2(rx, right_inner.top() + 44.0), Align2::LEFT_TOP, specs_line, FontId::new(11.0, FontFamily::Proportional), Color32::from_rgb(154, 178, 202));

    // Feature badges aligned to bottom of inner card
    let by = right_inner.bottom() - 22.0;
    let badge_font = FontId::new(9.5, FontFamily::Name("semibold".into()));
    let badges = [
        ("DX12.X", EMERALD),
        (if dlss_ready { "DLSS / RT" } else { "FSR / RT" }, CYAN),
        // Neutral: the coral of a badge beside the blue and green ones read as an error.
        ("F9 HUD · F10 MENU", SLATE),
    ];
    let mut bx = rx;
    for (label, col) in badges {
        let bw = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), badge_font.clone(), col).size().x) + 16.0;
        if bx + bw > right_inner.right() {
            break;
        }
        let br = Rect::from_min_size(pos2(bx, by), vec2(bw, 20.0));
        p.rect_filled(br, CornerRadius::same(4), Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 24));
        p.rect_stroke(br, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 95)), StrokeKind::Inside);
        p.text(br.center(), Align2::CENTER_CENTER, label, badge_font.clone(), col);
        bx += bw + 6.0;
    }
    p.rect_stroke(right_rect, CornerRadius::same(8), Stroke::new(1.0, GLASS_BORDER), StrokeKind::Inside);

    ui.add_space(6.0);
}
