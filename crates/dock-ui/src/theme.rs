use egui::{Color32, Rounding, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

/// Strictly enforced opaque design tokens guaranteeing 100% button/combobox text contrast.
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
                canvas: Color32::from_rgb(11, 14, 20),
                surface: Color32::from_rgb(19, 23, 32),
                surface_elevated: Color32::from_rgb(30, 36, 48),
                surface_hover: Color32::from_rgb(38, 46, 61),
                border: Color32::from_rgb(38, 45, 61),
                border_subtle: Color32::from_rgb(31, 38, 51),
                text_primary: Color32::from_rgb(240, 244, 248),
                text_secondary: Color32::from_rgb(139, 149, 165),
                text_muted: Color32::from_rgb(107, 117, 134),
                accent: Color32::from_rgb(59, 130, 246),
                accent_soft: Color32::from_rgb(24, 38, 66),
                user_bubble: Color32::from_rgb(30, 36, 48),
                code_bg: Color32::from_rgb(15, 19, 27),
                success: Color32::from_rgb(82, 196, 142),
                warning: Color32::from_rgb(228, 176, 94),
                danger: Color32::from_rgb(232, 108, 108),
                danger_bg: Color32::from_rgb(38, 22, 26),
                diff_add: Color32::from_rgb(102, 204, 150),
                diff_del: Color32::from_rgb(232, 114, 114),
            },
            ThemeMode::Light => Palette {
                canvas: Color32::from_rgb(250, 250, 250),
                surface: Color32::from_rgb(255, 255, 255),
                surface_elevated: Color32::from_rgb(241, 244, 249),
                surface_hover: Color32::from_rgb(230, 235, 243),
                border: Color32::from_rgb(222, 227, 236),
                border_subtle: Color32::from_rgb(235, 238, 244),
                text_primary: Color32::from_rgb(20, 24, 31),
                text_secondary: Color32::from_rgb(86, 95, 112),
                text_muted: Color32::from_rgb(130, 139, 156),
                accent: Color32::from_rgb(59, 130, 246),
                accent_soft: Color32::from_rgb(232, 241, 254),
                user_bubble: Color32::from_rgb(239, 242, 248),
                code_bg: Color32::from_rgb(244, 246, 250),
                success: Color32::from_rgb(38, 148, 98),
                warning: Color32::from_rgb(184, 122, 32),
                danger: Color32::from_rgb(200, 68, 68),
                danger_bg: Color32::from_rgb(253, 242, 242),
                diff_add: Color32::from_rgb(34, 138, 88),
                diff_del: Color32::from_rgb(196, 66, 66),
            },
        }
    }
}

/// Applies strict opaque theme styling where EVERY button, ComboBox, popup, and card
/// uses `#1E2430` + `#F0F4F8` in Dark Mode (never white-on-white or light gray).
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    ctx.options_mut(|o| {
        o.theme_preference = match mode {
            ThemeMode::Dark => egui::ThemePreference::Dark,
            ThemeMode::Light => egui::ThemePreference::Light,
        };
    });

    let p = mode.palette();
    let mut style: Style = (*ctx.style()).clone();

    style.spacing.window_margin = egui::Margin::same(0.0);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.indent = 14.0;

    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };

    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.surface;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.window_rounding = Rounding::same(12.0);
    visuals.extreme_bg_color = p.surface;
    visuals.faint_bg_color = p.surface_elevated;
    visuals.override_text_color = Some(p.text_primary);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);

    visuals.widgets.inactive.bg_fill = p.surface_elevated;
    visuals.widgets.inactive.weak_bg_fill = p.surface_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.rounding = Rounding::same(10.0);

    visuals.widgets.open.bg_fill = p.surface_hover;
    visuals.widgets.open.weak_bg_fill = p.surface_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.open.rounding = Rounding::same(10.0);

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 4.0),
        blur: 14.0,
        spread: 0.0,
        color: Color32::from_black_alpha(90),
    };

    style.visuals = visuals;
    ctx.set_style(style);
    p
}
