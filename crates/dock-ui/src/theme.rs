//! Calm, matte Antigravity-aesthetic visual design system for `gemini-dock`.
//!
//! Supports both **Dark** (default obsidian matte) and **Light** (crisp opaque paper-white)
//! modes with 100% opaque surfaces, whisper-thin borders, borderless ghost controls at rest,
//! and understated cobalt accents.

#![allow(dead_code)]

use egui::{Color32, Rounding, Stroke, Style, Theme, Visuals};

// ---------------------------------------------------------------------------
// Dark Palette Constants (Antigravity Matte Obsidian — Default)
// ---------------------------------------------------------------------------

pub const BG_CANVAS: Color32 = Color32::from_rgb(0x0E, 0x10, 0x14); // #0E1014
pub const BG_RAIL: Color32 = Color32::from_rgb(0x11, 0x13, 0x18); // #111318
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x14, 0x17, 0x1D); // #14171D
pub const BG_SURFACE_ELEVATED: Color32 = Color32::from_rgb(0x1A, 0x1E, 0x26); // #1A1E26
pub const BG_SURFACE_ACTIVE: Color32 = Color32::from_rgb(0x22, 0x27, 0x33); // #222733
pub const BG_CODE_HEADER: Color32 = Color32::from_rgb(0x17, 0x1B, 0x22); // #171B22
pub const BG_CODE_BODY: Color32 = Color32::from_rgb(0x10, 0x12, 0x18); // #101218

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x1D, 0x21, 0x2A); // #1D212A
pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(0x28, 0x2E, 0x3B); // #282E3B
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x38, 0x41, 0x52); // #384152
pub const BORDER_FOCUS: Color32 = Color32::from_rgb(0x5B, 0x8D, 0xEF); // #5B8DEF

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEC, 0xEF, 0xF4); // #ECEFF4
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9B, 0xA3, 0xB0); // #9BA3B0
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x64, 0x6D, 0x7C); // #646D7C

pub const ACCENT: Color32 = Color32::from_rgb(0x5B, 0x8D, 0xEF); // #5B8DEF
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x74, 0xA0, 0xF7); // #74A0F7
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x81, 0xA9, 0xF8); // #81A9F8
pub const ACCENT_TINT: Color32 = Color32::from_rgb(0x15, 0x21, 0x36); // #152136
pub const ACCENT_VIOLET: Color32 = Color32::from_rgb(0x8E, 0x7C, 0xF6); // #8E7CF6

pub const GREEN: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99); // #34D399
pub const GREEN_TINT: Color32 = Color32::from_rgb(0x11, 0x28, 0x22); // #112822
pub const AMBER: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24); // #FBBF24
pub const AMBER_TINT: Color32 = Color32::from_rgb(0x2A, 0x22, 0x13); // #2A2213
pub const RED: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71); // #F87171
pub const RED_TINT: Color32 = Color32::from_rgb(0x2B, 0x15, 0x18); // #2B1518
pub const CLOSE_DANGER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C); // #C42B1C

pub const SYNTAX_KEYWORD: Color32 = Color32::from_rgb(0xC0, 0x84, 0xFC); // #C084FC
pub const SYNTAX_STRING: Color32 = Color32::from_rgb(0x6E, 0xE7, 0xB7); // #6EE7B7
pub const SYNTAX_NUMBER: Color32 = Color32::from_rgb(0xFD, 0xBA, 0x74); // #FDBA74
pub const SYNTAX_TYPE: Color32 = Color32::from_rgb(0x7D, 0xD3, 0xFC); // #7DD3FC
pub const SYNTAX_COMMENT: Color32 = Color32::from_rgb(0x64, 0x74, 0x8B); // #64748B
pub const SYNTAX_PLAIN: Color32 = Color32::from_rgb(0xE2, 0xE8, 0xF0); // #E2E8F0

// ---------------------------------------------------------------------------
// Radii & Typography Scale Tokens
// ---------------------------------------------------------------------------

pub const RADIUS_COMPOSER: f32 = 14.0;
pub const RADIUS_CARD: f32 = 12.0;
pub const RADIUS_BTN: f32 = 8.0;
pub const RADIUS_PILL: f32 = 999.0;

pub const FONT_WELCOME: f32 = 22.0;
pub const FONT_SECTION: f32 = 14.0;
pub const FONT_CHAT: f32 = 13.5;
pub const FONT_CODE: f32 = 12.0;
pub const FONT_CONTROL: f32 = 12.0;
pub const FONT_META: f32 = 10.5;

// Compatibility aliases for incremental migration
pub const BG_MAIN: Color32 = BG_CANVAS;
pub const BG_CARD: Color32 = BG_SURFACE;
pub const BG_INPUT: Color32 = BG_SURFACE;
pub const BG_HOVER: Color32 = BG_SURFACE_ELEVATED;
pub const BG_ACTIVE: Color32 = ACCENT_TINT;
pub const BORDER: Color32 = BORDER_SUBTLE;
pub const BORDER_HOVER: Color32 = BORDER_DEFAULT;

// ---------------------------------------------------------------------------
// Dual Theme Mode & Semantic Palette
// ---------------------------------------------------------------------------

/// User-selectable color theme (`Dark` default or crisp opaque `Light`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    #[inline]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    #[inline]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// Parses `"light"` (case-insensitive) as `ThemeMode::Light`, defaulting to `Dark`.
    pub fn from_code(code: &str) -> Self {
        if code.trim().eq_ignore_ascii_case("light") {
            Self::Light
        } else {
            Self::Dark
        }
    }
}

/// Complete opaque semantic color palette for either Dark or Light mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    // Surfaces
    pub bg_canvas: Color32,
    pub bg_rail: Color32,
    pub bg_surface: Color32,
    pub bg_surface_elevated: Color32,
    pub bg_surface_active: Color32,
    pub bg_code_header: Color32,
    pub bg_code_body: Color32,

    // Borders
    pub border_subtle: Color32,
    pub border_default: Color32,
    pub border_strong: Color32,
    pub border_focus: Color32,

    // Text
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub on_accent: Color32,

    // Accents
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_tint: Color32,
    pub accent_violet: Color32,

    // Semantic
    pub green: Color32,
    pub green_tint: Color32,
    pub amber: Color32,
    pub amber_tint: Color32,
    pub red: Color32,
    pub red_tint: Color32,
    pub close_danger: Color32,
    pub backdrop_scrim: Color32,
    pub selection_bg: Color32,

    // Syntax highlighting
    pub syntax_keyword: Color32,
    pub syntax_string: Color32,
    pub syntax_number: Color32,
    pub syntax_type: Color32,
    pub syntax_comment: Color32,
    pub syntax_plain: Color32,
}

impl Palette {
    /// Calm, matte Antigravity-style obsidian dark palette.
    pub fn dark() -> Self {
        Self {
            bg_canvas: BG_CANVAS,
            bg_rail: BG_RAIL,
            bg_surface: BG_SURFACE,
            bg_surface_elevated: BG_SURFACE_ELEVATED,
            bg_surface_active: BG_SURFACE_ACTIVE,
            bg_code_header: BG_CODE_HEADER,
            bg_code_body: BG_CODE_BODY,

            border_subtle: BORDER_SUBTLE,
            border_default: BORDER_DEFAULT,
            border_strong: BORDER_STRONG,
            border_focus: BORDER_FOCUS,

            text_primary: TEXT_PRIMARY,
            text_secondary: TEXT_SECONDARY,
            text_muted: TEXT_MUTED,
            on_accent: Color32::WHITE,

            accent: ACCENT,
            accent_hover: ACCENT_HOVER,
            accent_soft: ACCENT_SOFT,
            accent_tint: ACCENT_TINT,
            accent_violet: ACCENT_VIOLET,

            green: GREEN,
            green_tint: GREEN_TINT,
            amber: AMBER,
            amber_tint: AMBER_TINT,
            red: RED,
            red_tint: RED_TINT,
            close_danger: CLOSE_DANGER,
            backdrop_scrim: Color32::from_rgba_unmultiplied(6, 8, 12, 168),
            selection_bg: Color32::from_rgba_unmultiplied(91, 141, 239, 64),

            syntax_keyword: SYNTAX_KEYWORD,
            syntax_string: SYNTAX_STRING,
            syntax_number: SYNTAX_NUMBER,
            syntax_type: SYNTAX_TYPE,
            syntax_comment: SYNTAX_COMMENT,
            syntax_plain: SYNTAX_PLAIN,
        }
    }

    /// Crisp, high-contrast opaque paper-white Antigravity/Linear light palette.
    pub fn light() -> Self {
        Self {
            bg_canvas: Color32::from_rgb(0xF8, 0xF9, 0xFB), // #F8F9FB
            bg_rail: Color32::from_rgb(0xF1, 0xF3, 0xF7),   // #F1F3F7
            bg_surface: Color32::from_rgb(0xFF, 0xFF, 0xFF), // #FFFFFF
            bg_surface_elevated: Color32::from_rgb(0xEE, 0xF1, 0xF6), // #EEF1F6
            bg_surface_active: Color32::from_rgb(0xE4, 0xE8, 0xF0), // #E4E8F0
            bg_code_header: Color32::from_rgb(0xF1, 0xF4, 0xF9), // #F1F4F9
            bg_code_body: Color32::from_rgb(0xF6, 0xF8, 0xFB), // #F6F8FB

            border_subtle: Color32::from_rgb(0xE5, 0xE8, 0xEF), // #E5E8EF
            border_default: Color32::from_rgb(0xD4, 0xD9, 0xE3), // #D4D9E3
            border_strong: Color32::from_rgb(0xB8, 0xC0, 0xCF), // #B8C0CF
            border_focus: Color32::from_rgb(0x2F, 0x6F, 0xED),  // #2F6FED

            text_primary: Color32::from_rgb(0x14, 0x18, 0x21), // #141821
            text_secondary: Color32::from_rgb(0x4A, 0x55, 0x68), // #4A5568
            text_muted: Color32::from_rgb(0x7B, 0x86, 0x98),   // #7B8698
            on_accent: Color32::WHITE,

            accent: Color32::from_rgb(0x2F, 0x6F, 0xED), // #2F6FED
            accent_hover: Color32::from_rgb(0x21, 0x59, 0xCC), // #2159CC
            accent_soft: Color32::from_rgb(0x3B, 0x7B, 0xFF), // #3B7BFF
            accent_tint: Color32::from_rgb(0xEB, 0xF2, 0xFF), // #EBF2FF
            accent_violet: Color32::from_rgb(0x6D, 0x5C, 0xE7), // #6D5CE7

            green: Color32::from_rgb(0x05, 0x96, 0x69), // #059669
            green_tint: Color32::from_rgb(0xEC, 0xFD, 0xF5), // #ECFDF5
            amber: Color32::from_rgb(0xD9, 0x77, 0x06), // #D97706
            amber_tint: Color32::from_rgb(0xFF, 0xFB, 0xEB), // #FFFBEB
            red: Color32::from_rgb(0xDC, 0x26, 0x26),   // #DC2626
            red_tint: Color32::from_rgb(0xFE, 0xF2, 0xF2), // #FEF2F2
            close_danger: CLOSE_DANGER,
            backdrop_scrim: Color32::from_rgba_unmultiplied(15, 23, 42, 88),
            selection_bg: Color32::from_rgba_unmultiplied(47, 111, 237, 46),

            syntax_keyword: Color32::from_rgb(0x7C, 0x3A, 0xED), // #7C3AED
            syntax_string: Color32::from_rgb(0x05, 0x96, 0x69),  // #059669
            syntax_number: Color32::from_rgb(0xD9, 0x77, 0x06),  // #D97706
            syntax_type: Color32::from_rgb(0x02, 0x84, 0xC7),    // #0284C7
            syntax_comment: Color32::from_rgb(0x64, 0x74, 0x8B), // #64748B
            syntax_plain: Color32::from_rgb(0x1E, 0x29, 0x3B),   // #1E293B
        }
    }

    #[inline]
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }
}

/// Convenience accessor returning the active `Palette` for `mode`.
#[inline]
pub fn palette(mode: ThemeMode) -> Palette {
    Palette::from_mode(mode)
}

/// Returns the active `Palette` derived from the current `egui::Context` theme.
#[inline]
pub fn active_palette(ctx: &egui::Context) -> Palette {
    if ctx.style().visuals.dark_mode {
        Palette::dark()
    } else {
        Palette::light()
    }
}

/// Applies the matte opaque Antigravity-aesthetic `egui` theme for `mode` (`Dark` or `Light`).
///
/// Surfaces are 100% opaque, buttons default to calm borderless ghost surfaces at rest,
/// hover/focus states use crisp hairlines, and scrollbars are sleek and thin.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    ctx.set_theme(if mode.is_dark() {
        Theme::Dark
    } else {
        Theme::Light
    });

    let p = Palette::from_mode(mode);
    let mut style = Style::default();
    let mut v = if mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    v.dark_mode = mode.is_dark();
    v.panel_fill = p.bg_canvas;
    v.window_fill = p.bg_surface;
    v.faint_bg_color = p.bg_surface;
    v.extreme_bg_color = p.bg_code_body;
    v.code_bg_color = p.bg_surface_elevated;
    v.override_text_color = Some(p.text_primary);
    v.hyperlink_color = p.accent_soft;
    v.warn_fg_color = p.amber;
    v.error_fg_color = p.red;

    v.window_rounding = Rounding::same(RADIUS_CARD);
    v.menu_rounding = Rounding::same(RADIUS_BTN);
    v.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;
    v.button_frame = true;

    // Non-interactive containers & separators
    v.widgets.noninteractive.bg_fill = p.bg_surface;
    v.widgets.noninteractive.weak_bg_fill = p.bg_surface;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.noninteractive.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.noninteractive.expansion = 0.0;

    // Inactive controls: calm ghost feel with zero heavy borders at rest
    v.widgets.inactive.bg_fill = p.bg_surface_elevated;
    v.widgets.inactive.weak_bg_fill = p.bg_surface;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.inactive.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.inactive.expansion = 0.0;

    // Hovered controls: gentle elevation & crisp subtle hairline
    v.widgets.hovered.bg_fill = p.bg_surface_elevated;
    v.widgets.hovered.weak_bg_fill = p.bg_surface_elevated;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_default);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.hovered.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.hovered.expansion = 0.0;

    // Active / pressed controls
    v.widgets.active.bg_fill = p.bg_surface_active;
    v.widgets.active.weak_bg_fill = p.bg_surface_active;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.border_focus);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.active.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.active.expansion = 0.0;

    // Open menus / comboboxes
    v.widgets.open.bg_fill = p.bg_surface_elevated;
    v.widgets.open.weak_bg_fill = p.bg_surface_elevated;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border_focus);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.open.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.open.expansion = 0.0;

    // Text selection & focus ring
    v.selection.bg_fill = p.selection_bg;
    v.selection.stroke = Stroke::new(1.0_f32, p.border_focus);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = egui::Margin::same(14.0);
    style.spacing.scroll = egui::style::ScrollStyle {
        floating: true,
        bar_width: 6.0,
        handle_min_length: 24.0,
        bar_inner_margin: 4.0,
        bar_outer_margin: 2.0,
        floating_width: 3.0,
        floating_allocated_width: 0.0,
        ..Default::default()
    };

    ctx.set_style(style);
}

/// Compatibility helper applying the default Dark theme.
pub fn apply_dark_theme(ctx: &egui::Context) {
    apply_theme(ctx, ThemeMode::Dark);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_mode_roundtrip() {
        assert_eq!(ThemeMode::from_code("light"), ThemeMode::Light);
        assert_eq!(ThemeMode::from_code("LIGHT"), ThemeMode::Light);
        assert_eq!(ThemeMode::from_code("dark"), ThemeMode::Dark);
        assert_eq!(ThemeMode::from_code("unknown"), ThemeMode::Dark);
        assert_eq!(ThemeMode::Dark.toggle(), ThemeMode::Light);
        assert_eq!(ThemeMode::Light.toggle(), ThemeMode::Dark);
        assert_eq!(ThemeMode::Dark.as_str(), "dark");
        assert_eq!(ThemeMode::Light.as_str(), "light");
    }

    #[test]
    fn palettes_are_100_percent_opaque_on_all_surfaces() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let p = palette(mode);
            for c in [
                p.bg_canvas,
                p.bg_rail,
                p.bg_surface,
                p.bg_surface_elevated,
                p.bg_surface_active,
                p.bg_code_header,
                p.bg_code_body,
            ] {
                assert_eq!(c.a(), 255, "surface color must be 100% opaque in {mode:?}");
            }
        }
    }
}
