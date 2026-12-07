use egui::{Color32, Rounding, Stroke, Style, Visuals};

/// Applies a sleek, ultra-thin-bezel dark theme tailored for a 380-420px right-edge AI sidebar.
pub fn apply_thin_bezel_theme(ctx: &egui::Context) {
    let mut style: Style = (*ctx.style()).clone();

    // Ultra-thin bezels and compact spacing so content fills the 400px sidebar cleanly.
    style.spacing.window_margin = egui::Margin::same(4.0);
    style.spacing.item_spacing = egui::vec2(5.0, 5.0);
    style.spacing.button_padding = egui::vec2(7.0, 4.0);
    style.spacing.indent = 12.0;

    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(15, 17, 23); // Deep slate #0F1117
    visuals.window_fill = Color32::from_rgb(15, 17, 23);
    visuals.extreme_bg_color = Color32::from_rgb(22, 26, 36); // Input / code bg
    visuals.faint_bg_color = Color32::from_rgb(20, 24, 33);

    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(22, 27, 38);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(38, 46, 64));
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(28, 34, 48);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(45, 55, 76));
    visuals.widgets.inactive.rounding = Rounding::same(7.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 48, 68);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(96, 165, 250));
    visuals.widgets.hovered.rounding = Rounding::same(7.0);

    visuals.widgets.active.bg_fill = Color32::from_rgb(48, 66, 98);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(120, 190, 255));
    visuals.widgets.active.rounding = Rounding::same(7.0);

    visuals.selection.bg_fill = Color32::from_rgb(37, 99, 235);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(147, 197, 253));

    style.visuals = visuals;
    ctx.set_style(style);
}
