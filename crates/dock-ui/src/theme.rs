//! Ultra-clean borderless, monochrome-first visual design system for `gemini-dock`.
//!
//! Supports both **Dark** (matte obsidian) and **Light** (crisp paper-white) modes as
//! exact structural twins: 100% opaque tonal surfaces, `Stroke::NONE` controls by default,
//! uniform radii (`6px` / `8px` / `10px`), one disciplined cobalt accent, and whisper-thin
//! neutral slate scrollbars.

#![allow(dead_code)]

use egui::{
    Color32, CursorIcon, FontId, Frame, Margin, Response, RichText, Rounding, Stroke, Style,
    TextStyle, Theme, Ui, Visuals,
};

// ---------------------------------------------------------------------------
// Dark Palette Constants (Monochrome-First Matte Obsidian — Default)
// ---------------------------------------------------------------------------

pub const BG_CANVAS: Color32 = Color32::from_rgb(0x0F, 0x11, 0x15); // #0F1115
pub const BG_RAIL: Color32 = Color32::from_rgb(0x13, 0x16, 0x1B); // #13161B
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x17, 0x1B, 0x22); // #171B22
pub const BG_SURFACE_ELEVATED: Color32 = Color32::from_rgb(0x1E, 0x23, 0x2C); // #1E232C
pub const BG_SURFACE_ACTIVE: Color32 = Color32::from_rgb(0x25, 0x2B, 0x36); // #252B36
pub const BG_CODE_HEADER: Color32 = Color32::from_rgb(0x18, 0x1C, 0x24); // #181C24
pub const BG_CODE_BODY: Color32 = Color32::from_rgb(0x12, 0x15, 0x1B); // #12151B

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x1E, 0x22, 0x2B); // #1E222B
pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(0x26, 0x2B, 0x36); // #262B36
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x34, 0x3C, 0x4B); // #343C4B
pub const BORDER_FOCUS: Color32 = Color32::from_rgb(0x4C, 0x82, 0xF7); // #4C82F7

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEC, 0xEF, 0xF4); // #ECEFF4
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9C, 0xA3, 0xAF); // #9CA3AF
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x6B, 0x72, 0x80); // #6B7280

// Single disciplined cobalt accent
pub const ACCENT: Color32 = Color32::from_rgb(0x4C, 0x82, 0xF7); // #4C82F7
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x61, 0x92, 0xFA); // #6192FA
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x7E, 0xA8, 0xFC); // #7EA8FC
pub const ACCENT_TINT: Color32 = Color32::from_rgb(0x16, 0x22, 0x38); // #162238
pub const ACCENT_VIOLET: Color32 = Color32::from_rgb(0x7C, 0x85, 0xF2); // #7C85F2

// Understated semantic tones for tiny status dots & inline alerts only
pub const GREEN: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99); // #34D399
pub const GREEN_TINT: Color32 = Color32::from_rgb(0x13, 0x23, 0x1E); // #13231E
pub const AMBER: Color32 = Color32::from_rgb(0xE5, 0xA9, 0x3B); // #E5A93B
pub const AMBER_TINT: Color32 = Color32::from_rgb(0x24, 0x1F, 0x14); // #241F14
pub const RED: Color32 = Color32::from_rgb(0xE8, 0x6B, 0x6B); // #E86B6B
pub const RED_TINT: Color32 = Color32::from_rgb(0x26, 0x16, 0x18); // #261618
pub const CLOSE_DANGER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C); // #C42B1C

pub const SYNTAX_KEYWORD: Color32 = Color32::from_rgb(0xC0, 0x84, 0xFC); // #C084FC
pub const SYNTAX_STRING: Color32 = Color32::from_rgb(0x6E, 0xE7, 0xB7); // #6EE7B7
pub const SYNTAX_NUMBER: Color32 = Color32::from_rgb(0xFD, 0xBA, 0x74); // #FDBA74
pub const SYNTAX_TYPE: Color32 = Color32::from_rgb(0x7D, 0xD3, 0xFC); // #7DD3FC
pub const SYNTAX_COMMENT: Color32 = Color32::from_rgb(0x6B, 0x72, 0x80); // #6B7280
pub const SYNTAX_PLAIN: Color32 = Color32::from_rgb(0xE2, 0xE8, 0xF0); // #E2E8F0

// ---------------------------------------------------------------------------
// Unified Radii, Spacing Rhythm & Typography Scale Tokens
// ---------------------------------------------------------------------------

pub const RADIUS_COMPOSER: f32 = 10.0;
pub const RADIUS_CARD: f32 = 8.0;
pub const RADIUS_BTN: f32 = 6.0;
pub const RADIUS_PILL: f32 = 6.0;

pub const SPACE_CARD_PAD: f32 = 16.0;
pub const SPACE_CARD_GAP: f32 = 12.0;
pub const SPACE_CONTROL_GAP: f32 = 8.0;
pub const CONTROL_HEIGHT: f32 = 32.0;

pub const FONT_WELCOME: f32 = 26.0;
pub const FONT_SECTION: f32 = 16.0;
pub const FONT_CHAT: f32 = 14.5;
pub const FONT_CODE: f32 = 13.0;
pub const FONT_CONTROL: f32 = 13.0;
pub const FONT_META: f32 = 11.5;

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

    // Borders (used sparingly: window edge, focused input, selected option)
    pub border_subtle: Color32,
    pub border_default: Color32,
    pub border_strong: Color32,
    pub border_focus: Color32,

    // Text
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub on_accent: Color32,

    // Single primary accent
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_tint: Color32,
    pub accent_violet: Color32,

    // Understated semantic tones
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
    /// Monochrome-first matte obsidian dark palette.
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
            selection_bg: Color32::from_rgba_unmultiplied(76, 130, 247, 64),

            syntax_keyword: SYNTAX_KEYWORD,
            syntax_string: SYNTAX_STRING,
            syntax_number: SYNTAX_NUMBER,
            syntax_type: SYNTAX_TYPE,
            syntax_comment: SYNTAX_COMMENT,
            syntax_plain: SYNTAX_PLAIN,
        }
    }

    /// Crisp, high-contrast opaque paper-white light palette (structural twin of Dark).
    pub fn light() -> Self {
        Self {
            bg_canvas: Color32::from_rgb(0xFF, 0xFF, 0xFF), // #FFFFFF
            bg_rail: Color32::from_rgb(0xF6, 0xF7, 0xF9),   // #F6F7F9
            bg_surface: Color32::from_rgb(0xF4, 0xF5, 0xF8), // #F4F5F8
            bg_surface_elevated: Color32::from_rgb(0xEB, 0xEE, 0xF3), // #EBEEF3
            bg_surface_active: Color32::from_rgb(0xE2, 0xE6, 0xEE), // #E2E6EE
            bg_code_header: Color32::from_rgb(0xF0, 0xF2, 0xF6), // #F0F2F6
            bg_code_body: Color32::from_rgb(0xF7, 0xF8, 0xFA), // #F7F8FA

            border_subtle: Color32::from_rgb(0xE6, 0xE8, 0xEE), // #E6E8EE
            border_default: Color32::from_rgb(0xD8, 0xDC, 0xE5), // #D8DCE5
            border_strong: Color32::from_rgb(0xBF, 0xC6, 0xD4), // #BFC6D4
            border_focus: Color32::from_rgb(0x25, 0x63, 0xEB),  // #2563EB

            text_primary: Color32::from_rgb(0x11, 0x18, 0x27), // #111827
            text_secondary: Color32::from_rgb(0x4B, 0x55, 0x63), // #4B5563
            text_muted: Color32::from_rgb(0x8B, 0x95, 0xA5),   // #8B95A5
            on_accent: Color32::WHITE,

            accent: Color32::from_rgb(0x25, 0x63, 0xEB), // #2563EB
            accent_hover: Color32::from_rgb(0x1D, 0x4E, 0xD8), // #1D4ED8
            accent_soft: Color32::from_rgb(0x25, 0x63, 0xEB), // #2563EB
            accent_tint: Color32::from_rgb(0xEE, 0xF4, 0xFF), // #EEF4FF
            accent_violet: Color32::from_rgb(0x4F, 0x46, 0xE5), // #4F46E5

            green: Color32::from_rgb(0x16, 0xA3, 0x4A), // #16A34A
            green_tint: Color32::from_rgb(0xEF, 0xF7, 0xF2), // #EFF7F2
            amber: Color32::from_rgb(0xB4, 0x53, 0x09), // #B45309
            amber_tint: Color32::from_rgb(0xFA, 0xF5, 0xEB), // #FAF5EB
            red: Color32::from_rgb(0xDC, 0x26, 0x26),   // #DC2626
            red_tint: Color32::from_rgb(0xFD, 0xF2, 0xF2), // #FDF2F2
            close_danger: CLOSE_DANGER,
            backdrop_scrim: Color32::from_rgba_unmultiplied(15, 23, 42, 72),
            selection_bg: Color32::from_rgba_unmultiplied(37, 99, 235, 42),

            syntax_keyword: Color32::from_rgb(0x7C, 0x3A, 0xED), // #7C3AED
            syntax_string: Color32::from_rgb(0x05, 0x96, 0x69),  // #059669
            syntax_number: Color32::from_rgb(0xC2, 0x6B, 0x08),  // #C26B08
            syntax_type: Color32::from_rgb(0x02, 0x84, 0xC7),    // #0284C7
            syntax_comment: Color32::from_rgb(0x6B, 0x72, 0x80), // #6B7280
            syntax_plain: Color32::from_rgb(0x1F, 0x29, 0x37),   // #1F2937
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

// ---------------------------------------------------------------------------
// Unified Borderless Component Helpers (Primary / Secondary / Ghost / Card)
// ---------------------------------------------------------------------------

/// Primary CTA button: solid `p.accent` fill + `p.on_accent` text, `6px` radius, zero stroke.
pub fn primary_button(ui: &mut Ui, label: &str, p: &Palette) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = p.accent;
        w.hovered.weak_bg_fill = p.accent_hover;
        w.active.weak_bg_fill = p.accent_hover;
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.bg_stroke = Stroke::NONE;
        w.active.bg_stroke = Stroke::NONE;

        let text = RichText::new(label).size(FONT_CONTROL).color(p.on_accent);
        let resp = ui.add(
            egui::Button::new(text)
                .rounding(Rounding::same(RADIUS_BTN))
                .min_size(egui::vec2(0.0, CONTROL_HEIGHT)),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        resp
    })
    .inner
}

/// Secondary tonal button: `bg_surface_elevated` -> `bg_surface_active` hover, zero stroke.
pub fn secondary_button(ui: &mut Ui, label: &str, p: &Palette) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = p.bg_surface_elevated;
        w.hovered.weak_bg_fill = p.bg_surface_active;
        w.active.weak_bg_fill = p.bg_surface_active;
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.bg_stroke = Stroke::NONE;
        w.active.bg_stroke = Stroke::NONE;

        let fg = p.text_primary;
        let text = RichText::new(label).size(FONT_CONTROL).color(fg);
        let resp = ui.add(
            egui::Button::new(text)
                .rounding(Rounding::same(RADIUS_BTN))
                .min_size(egui::vec2(0.0, CONTROL_HEIGHT)),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        resp
    })
    .inner
}

/// Ghost button: transparent at rest -> `bg_surface_elevated` hover, zero stroke.
pub fn ghost_button(ui: &mut Ui, label: &str, p: &Palette) -> Response {
    ui.scope(|ui| {
        let vis = ui.visuals_mut();
        vis.override_text_color = None;
        vis.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        vis.widgets.hovered.weak_bg_fill = p.bg_surface_elevated;
        vis.widgets.active.weak_bg_fill = p.bg_surface_active;
        vis.widgets.inactive.bg_stroke = Stroke::NONE;
        vis.widgets.hovered.bg_stroke = Stroke::NONE;
        vis.widgets.active.bg_stroke = Stroke::NONE;
        vis.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_secondary);
        vis.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        vis.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

        let resp = ui.add(
            egui::Button::new(RichText::new(label).size(FONT_CONTROL))
                .rounding(Rounding::same(RADIUS_BTN))
                .min_size(egui::vec2(0.0, CONTROL_HEIGHT)),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        resp
    })
    .inner
}

/// Borderless tonal card frame (`bg_surface`, `8px` radius, `16px` padding).
/// Draws a crisp `1px` `p.accent` border ONLY when `selected` is `true`.
#[inline]
pub fn card_frame(p: &Palette, selected: bool) -> Frame {
    Frame::none()
        .fill(p.bg_surface)
        .rounding(Rounding::same(RADIUS_CARD))
        .inner_margin(Margin::same(SPACE_CARD_PAD))
        .stroke(if selected {
            Stroke::new(1.0_f32, p.accent)
        } else {
            Stroke::NONE
        })
}

/// Applies the ultra-clean borderless `egui` theme for `mode` (`Dark` or `Light`).
///
/// Surfaces are 100% opaque, all default widget strokes are `Stroke::NONE`, typography is
/// spacious for Windows 11 HiDPI readability, and scrollbars use whisper-thin neutral slate.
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
    v.extreme_bg_color = p.bg_surface;
    v.code_bg_color = p.bg_surface_elevated;
    v.override_text_color = Some(p.text_primary);
    v.hyperlink_color = p.accent_soft;
    v.warn_fg_color = p.amber;
    v.error_fg_color = p.red;

    v.window_rounding = Rounding::same(RADIUS_COMPOSER);
    v.menu_rounding = Rounding::same(RADIUS_CARD);
    v.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;
    v.button_frame = true;

    // Soft neutral slate scrollbar handles (never harsh black in Light mode).
    let (handle_idle, handle_hover, handle_active) = if mode.is_dark() {
        (
            Color32::from_rgb(0x34, 0x3B, 0x48), // #343B48
            Color32::from_rgb(0x4B, 0x55, 0x68), // #4B5568
            Color32::from_rgb(0x6B, 0x72, 0x80), // #6B7280
        )
    } else {
        (
            Color32::from_rgb(0xCB, 0xD2, 0xDC), // #CBD2DC
            Color32::from_rgb(0x9C, 0xA3, 0xAF), // #9CA3AF
            Color32::from_rgb(0x8B, 0x95, 0xA5), // #8B95A5
        )
    };

    // Non-interactive containers: zero outline
    v.widgets.noninteractive.bg_fill = p.bg_surface;
    v.widgets.noninteractive.weak_bg_fill = p.bg_surface;
    v.widgets.noninteractive.bg_stroke = Stroke::NONE;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.noninteractive.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.noninteractive.expansion = 0.0;

    // Inactive controls: borderless tonal surface
    v.widgets.inactive.bg_fill = handle_idle;
    v.widgets.inactive.weak_bg_fill = p.bg_surface_elevated;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.inactive.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.inactive.expansion = 0.0;

    // Hovered controls: gentle tonal elevation, zero outline
    v.widgets.hovered.bg_fill = handle_hover;
    v.widgets.hovered.weak_bg_fill = p.bg_surface_active;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.hovered.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.hovered.expansion = 0.0;

    // Active / pressed controls: clean tonal press, zero outline
    v.widgets.active.bg_fill = handle_active;
    v.widgets.active.weak_bg_fill = p.bg_surface_active;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.active.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.active.expansion = 0.0;

    // Open menus / comboboxes: borderless elevated surface
    v.widgets.open.bg_fill = p.bg_surface_elevated;
    v.widgets.open.weak_bg_fill = p.bg_surface_elevated;
    v.widgets.open.bg_stroke = Stroke::NONE;
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.open.rounding = Rounding::same(RADIUS_BTN);
    v.widgets.open.expansion = 0.0;

    // Text selection & focus accent
    v.selection.bg_fill = p.selection_bg;
    v.selection.stroke = Stroke::new(1.0_f32, p.border_focus);

    style.visuals = v;
    let ts = &mut style.text_styles;
    ts.insert(TextStyle::Heading, FontId::proportional(FONT_SECTION));
    ts.insert(TextStyle::Body, FontId::proportional(FONT_CHAT));
    ts.insert(TextStyle::Button, FontId::proportional(FONT_CONTROL));
    ts.insert(TextStyle::Monospace, FontId::monospace(FONT_CODE));
    ts.insert(TextStyle::Small, FontId::proportional(FONT_META));

    style.spacing.item_spacing = egui::vec2(SPACE_CONTROL_GAP, SPACE_CONTROL_GAP);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size = egui::vec2(40.0, CONTROL_HEIGHT);
    style.spacing.window_margin = Margin::same(SPACE_CARD_PAD);

    // Whisper-thin floating scrollbar matched to neutral slate palette
    style.spacing.scroll.bar_width = 4.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.bar_outer_margin = 3.0;
    style.spacing.scroll.handle_min_length = 28.0;
    style.spacing.scroll.floating_width = 3.0;
    style.spacing.scroll.floating_allocated_width = 0.0;
    style.spacing.scroll.foreground_color = false;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.0;
    style.spacing.scroll.interact_background_opacity = 0.0;
    style.spacing.scroll.dormant_handle_opacity = 0.22;
    style.spacing.scroll.active_handle_opacity = 0.55;
    style.spacing.scroll.interact_handle_opacity = 0.75;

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

    #[test]
    fn apply_theme_enforces_borderless_controls_and_soft_scrollbars() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let ctx = egui::Context::default();
            apply_theme(&ctx, mode);
            let style = ctx.style();
            let w = &style.visuals.widgets;

            assert_eq!(w.noninteractive.bg_stroke, Stroke::NONE);
            assert_eq!(w.inactive.bg_stroke, Stroke::NONE);
            assert_eq!(w.hovered.bg_stroke, Stroke::NONE);
            assert_eq!(w.active.bg_stroke, Stroke::NONE);

            assert!(!style.spacing.scroll.foreground_color);
            assert!((style.spacing.scroll.bar_width - 4.0).abs() < f32::EPSILON);
            assert!(style.spacing.scroll.floating);
            if mode.is_dark() {
                assert_eq!(w.inactive.bg_fill, Color32::from_rgb(0x34, 0x3B, 0x48));
            } else {
                assert_eq!(w.inactive.bg_fill, Color32::from_rgb(0xCB, 0xD2, 0xDC));
            }
        }
    }
}
