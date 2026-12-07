use egui::{Color32, Rounding, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

/// Curated low-chroma palette combining Preset 4 (Linear/Cursor Charcoal Dark)
/// and Preset 3 (Studio Editorial Light) with crisp contrast and zero garish primaries.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    pub rail_bg: Color32,
    pub surface: Color32,
    pub surface_elevated: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub border_subtle: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub user_bubble: Color32,
    pub code_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub danger_bg: Color32,
    pub diff_add: Color32,
    pub diff_del: Color32,
}

impl ThemeMode {
    pub fn palette(self) -> Palette {
        match self {
            ThemeMode::Dark => Palette {
                canvas: Color32::from_rgb(17, 19, 24),
                rail_bg: Color32::from_rgb(13, 15, 20),
                surface: Color32::from_rgb(22, 25, 32),
                surface_elevated: Color32::from_rgb(28, 32, 41),
                surface_hover: Color32::from_rgb(35, 40, 52),
                border: Color32::from_rgb(42, 48, 62),
                border_subtle: Color32::from_rgb(30, 34, 44),
                text_primary: Color32::from_rgb(238, 241, 247),
                text_secondary: Color32::from_rgb(166, 174, 190),
                text_muted: Color32::from_rgb(112, 120, 138),
                accent: Color32::from_rgb(118, 148, 246),
                accent_soft: Color32::from_rgb(26, 35, 58),
                user_bubble: Color32::from_rgb(30, 35, 47),
                code_bg: Color32::from_rgb(14, 16, 21),
                success: Color32::from_rgb(102, 194, 150),
                warning: Color32::from_rgb(224, 176, 104),
                danger: Color32::from_rgb(224, 114, 114),
                danger_bg: Color32::from_rgb(38, 23, 26),
                diff_add: Color32::from_rgb(112, 202, 154),
                diff_del: Color32::from_rgb(224, 122, 122),
            },
            ThemeMode::Light => Palette {
                canvas: Color32::from_rgb(250, 250, 250),
                rail_bg: Color32::from_rgb(244, 244, 245),
                surface: Color32::from_rgb(255, 255, 255),
                surface_elevated: Color32::from_rgb(242, 244, 248),
                surface_hover: Color32::from_rgb(234, 237, 243),
                border: Color32::from_rgb(224, 228, 235),
                border_subtle: Color32::from_rgb(236, 238, 242),
                text_primary: Color32::from_rgb(20, 22, 26),
                text_secondary: Color32::from_rgb(78, 85, 100),
                text_muted: Color32::from_rgb(128, 136, 152),
                accent: Color32::from_rgb(79, 110, 242),
                accent_soft: Color32::from_rgb(236, 241, 254),
                user_bubble: Color32::from_rgb(240, 242, 247),
                code_bg: Color32::from_rgb(245, 246, 249),
                success: Color32::from_rgb(44, 146, 102),
                warning: Color32::from_rgb(184, 124, 36),
                danger: Color32::from_rgb(196, 74, 74),
                danger_bg: Color32::from_rgb(253, 243, 243),
                diff_add: Color32::from_rgb(38, 138, 92),
                diff_del: Color32::from_rgb(192, 68, 68),
            },
        }
    }
}

/// Applies precision PC desktop styling with compact 26px-scale mouse controls.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let p = mode.palette();
    let mut style: Style = (*ctx.style()).clone();

    style.spacing.window_margin = egui::Margin::same(0.0);
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(7.0, 3.5);
    style.spacing.interact_size.y = 24.0;
    style.spacing.indent = 14.0;

    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };

    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.canvas;
    visuals.extreme_bg_color = p.surface;
    visuals.faint_bg_color = p.surface_elevated;
    visuals.override_text_color = Some(p.text_primary);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);

    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::TRANSPARENT);
    visuals.widgets.inactive.rounding = Rounding::same(6.0);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.rounding = Rounding::same(6.0);

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    style.visuals = visuals;
    ctx.set_style(style);
    p
}
