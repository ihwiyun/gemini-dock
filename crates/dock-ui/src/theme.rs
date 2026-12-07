use egui::{Color32, Rounding, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

/// Curated low-chroma design tokens inspired by modern editorial AI workspaces (zero harsh primaries).
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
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
                canvas: Color32::from_rgb(13, 15, 20),
                surface: Color32::from_rgb(20, 23, 31),
                surface_elevated: Color32::from_rgb(26, 30, 41),
                surface_hover: Color32::from_rgb(33, 38, 52),
                border: Color32::from_rgb(40, 46, 62),
                border_subtle: Color32::from_rgb(29, 34, 46),
                text_primary: Color32::from_rgb(232, 236, 244),
                text_secondary: Color32::from_rgb(163, 171, 189),
                text_muted: Color32::from_rgb(112, 121, 142),
                accent: Color32::from_rgb(122, 152, 248),
                accent_soft: Color32::from_rgb(27, 36, 61),
                user_bubble: Color32::from_rgb(28, 35, 52),
                code_bg: Color32::from_rgb(16, 19, 26),
                success: Color32::from_rgb(104, 196, 154),
                warning: Color32::from_rgb(224, 176, 104),
                danger: Color32::from_rgb(224, 114, 114),
                danger_bg: Color32::from_rgb(36, 22, 25),
                diff_add: Color32::from_rgb(110, 200, 152),
                diff_del: Color32::from_rgb(224, 120, 120),
            },
            ThemeMode::Light => Palette {
                canvas: Color32::from_rgb(248, 249, 251),
                surface: Color32::from_rgb(255, 255, 255),
                surface_elevated: Color32::from_rgb(241, 244, 249),
                surface_hover: Color32::from_rgb(232, 237, 245),
                border: Color32::from_rgb(222, 227, 236),
                border_subtle: Color32::from_rgb(235, 238, 244),
                text_primary: Color32::from_rgb(24, 28, 38),
                text_secondary: Color32::from_rgb(82, 91, 110),
                text_muted: Color32::from_rgb(130, 139, 158),
                accent: Color32::from_rgb(79, 110, 242),
                accent_soft: Color32::from_rgb(235, 240, 254),
                user_bubble: Color32::from_rgb(236, 241, 250),
                code_bg: Color32::from_rgb(243, 245, 249),
                success: Color32::from_rgb(46, 148, 104),
                warning: Color32::from_rgb(184, 126, 36),
                danger: Color32::from_rgb(198, 76, 76),
                danger_bg: Color32::from_rgb(253, 242, 242),
                diff_add: Color32::from_rgb(38, 138, 92),
                diff_del: Color32::from_rgb(192, 68, 68),
            },
        }
    }
}

/// Applies the refined thin-bezel Dark or Light theme to the egui context.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let p = mode.palette();
    let mut style: Style = (*ctx.style()).clone();

    style.spacing.window_margin = egui::Margin::same(4.0);
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.5);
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
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);

    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.weak_bg_fill = p.surface_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.inactive.rounding = Rounding::same(8.0);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.hovered.rounding = Rounding::same(8.0);

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.rounding = Rounding::same(8.0);

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    style.visuals = visuals;
    ctx.set_style(style);
    p
}
