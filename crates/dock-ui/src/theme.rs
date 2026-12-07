use egui::{Color32, Rounding, Stroke};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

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
                surface_hover: Color32::from_rgb(39, 47, 63),
                border: Color32::from_rgb(38, 45, 61),
                border_subtle: Color32::from_rgb(31, 38, 51),
                text_primary: Color32::from_rgb(240, 244, 248),
                text_secondary: Color32::from_rgb(139, 149, 165),
                text_muted: Color32::from_rgb(107, 117, 134),
                accent: Color32::from_rgb(59, 130, 246),
                accent_soft: Color32::from_rgb(24, 38, 66),
                user_bubble: Color32::from_rgb(30, 36, 48),
                code_bg: Color32::from_rgb(15, 19, 27),
                success: Color32::from_rgb(64, 196, 128),
                warning: Color32::from_rgb(230, 178, 92),
                danger: Color32::from_rgb(232, 108, 108),
                danger_bg: Color32::from_rgb(38, 22, 26),
                diff_add: Color32::from_rgb(102, 204, 150),
                diff_del: Color32::from_rgb(232, 114, 114),
            },
            ThemeMode::Light => Palette {
                canvas: Color32::from_rgb(248, 249, 251),
                surface: Color32::from_rgb(255, 255, 255),
                surface_elevated: Color32::from_rgb(239, 242, 248),
                surface_hover: Color32::from_rgb(228, 233, 242),
                border: Color32::from_rgb(218, 224, 234),
                border_subtle: Color32::from_rgb(232, 236, 242),
                text_primary: Color32::from_rgb(22, 26, 35),
                text_secondary: Color32::from_rgb(88, 97, 114),
                text_muted: Color32::from_rgb(132, 141, 158),
                accent: Color32::from_rgb(59, 130, 246),
                accent_soft: Color32::from_rgb(230, 239, 254),
                user_bubble: Color32::from_rgb(236, 240, 248),
                code_bg: Color32::from_rgb(243, 245, 249),
                success: Color32::from_rgb(36, 154, 98),
                warning: Color32::from_rgb(186, 124, 30),
                danger: Color32::from_rgb(200, 68, 68),
                danger_bg: Color32::from_rgb(253, 242, 242),
                diff_add: Color32::from_rgb(34, 138, 88),
                diff_del: Color32::from_rgb(196, 66, 66),
            },
        }
    }
}

/// Applies `catppuccin-egui` (MOCHA / LATTE) and locks opaque `#0B0E14` / `#131720` / `#1E2430`
/// high-contrast widget fills so buttons and comboboxes NEVER suffer white-on-white contrast bugs.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Dark => {
            ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
            catppuccin_egui::set_theme(ctx, catppuccin_egui::MOCHA);
        }
        ThemeMode::Light => {
            ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Light);
            catppuccin_egui::set_theme(ctx, catppuccin_egui::LATTE);
        }
    }

    let p = mode.palette();
    ctx.style_mut(|style| {
        style.spacing.window_margin = egui::Margin::same(0.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(11.0, 5.5);
        style.spacing.interact_size.y = 28.0;

        let v = &mut style.visuals;
        v.panel_fill = p.canvas;
        v.window_fill = p.surface;
        v.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
        v.window_rounding = Rounding::same(12.0);
        v.extreme_bg_color = p.surface;
        v.faint_bg_color = p.surface_elevated;
        v.override_text_color = Some(p.text_primary);

        v.widgets.noninteractive.bg_fill = p.surface;
        v.widgets.noninteractive.weak_bg_fill = p.surface;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        v.widgets.noninteractive.rounding = Rounding::same(10.0);

        v.widgets.inactive.bg_fill = p.surface_elevated;
        v.widgets.inactive.weak_bg_fill = p.surface_elevated;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        v.widgets.inactive.rounding = Rounding::same(10.0);

        v.widgets.hovered.bg_fill = p.surface_hover;
        v.widgets.hovered.weak_bg_fill = p.surface_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        v.widgets.hovered.rounding = Rounding::same(10.0);

        v.widgets.active.bg_fill = p.accent_soft;
        v.widgets.active.weak_bg_fill = p.accent_soft;
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        v.widgets.active.rounding = Rounding::same(10.0);

        v.widgets.open.bg_fill = p.surface_hover;
        v.widgets.open.weak_bg_fill = p.surface_hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
        v.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        v.widgets.open.rounding = Rounding::same(10.0);

        v.selection.bg_fill = p.accent_soft;
        v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    });

    p
}
