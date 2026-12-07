use egui::{Color32, Rounding, Stroke, Style, Visuals};

/// Exact opaque dark palette for `gemini-dock` v0.4.0 (ZERO transparency bleed, ZERO white buttons).
pub const BG_MAIN: Color32 = Color32::from_rgb(11, 14, 20); // #0B0E14
pub const BG_CARD: Color32 = Color32::from_rgb(17, 22, 34); // #111622
pub const BG_INPUT: Color32 = Color32::from_rgb(22, 27, 38); // #161B26
pub const BG_HOVER: Color32 = Color32::from_rgb(30, 36, 48); // #1E2430
pub const BG_ACTIVE: Color32 = Color32::from_rgb(26, 38, 64); // #1A2640
pub const BORDER: Color32 = Color32::from_rgb(31, 38, 51); // #1F2633
pub const BORDER_HOVER: Color32 = Color32::from_rgb(46, 56, 77); // #2E384D
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 244, 248); // #F0F4F8
pub const TEXT_MUTED: Color32 = Color32::from_rgb(139, 149, 165); // #8B95A5
pub const ACCENT: Color32 = Color32::from_rgb(59, 130, 246); // #3B82F6
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(96, 165, 250); // #60A5FA
pub const GREEN: Color32 = Color32::from_rgb(52, 211, 153); // #34D399
pub const AMBER: Color32 = Color32::from_rgb(251, 191, 36); // #FBBF24
pub const RED: Color32 = Color32::from_rgb(248, 113, 113); // #F87171

pub fn apply_dark_theme(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut v = Visuals::dark();

    v.panel_fill = BG_MAIN;
    v.window_fill = BG_CARD;
    v.faint_bg_color = BG_CARD;
    v.extreme_bg_color = BG_INPUT;
    v.code_bg_color = BG_MAIN;
    v.override_text_color = Some(TEXT_PRIMARY);

    v.window_rounding = Rounding::same(10.0);
    v.menu_rounding = Rounding::same(8.0);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;

    // Non-interactive widgets
    v.widgets.noninteractive.bg_fill = BG_CARD;
    v.widgets.noninteractive.weak_bg_fill = BG_CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.noninteractive.rounding = Rounding::same(8.0);

    // Inactive buttons / chips (NEVER light gray!)
    v.widgets.inactive.bg_fill = BG_INPUT;
    v.widgets.inactive.weak_bg_fill = BG_INPUT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.inactive.rounding = Rounding::same(8.0);

    // Hovered buttons / chips
    v.widgets.hovered.bg_fill = BG_HOVER;
    v.widgets.hovered.weak_bg_fill = BG_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HOVER);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.hovered.rounding = Rounding::same(8.0);

    // Active / pressed
    v.widgets.active.bg_fill = BG_ACTIVE;
    v.widgets.active.weak_bg_fill = BG_ACTIVE;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.active.rounding = Rounding::same(8.0);

    v.widgets.open.bg_fill = BG_HOVER;
    v.widgets.open.weak_bg_fill = BG_HOVER;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

    v.selection.bg_fill = Color32::from_rgba_unmultiplied(59, 130, 246, 70);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = egui::Margin::same(12.0);
    ctx.set_style(style);
}
