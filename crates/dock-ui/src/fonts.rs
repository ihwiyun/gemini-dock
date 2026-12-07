//! Lean, locale-aware OS font loader for `gemini-dock`.
//!
//! Avoids eager loading of all CJK font packs (~48 MB) at startup by loading only
//! the active locale's primary CJK font (cutting idle RAM dramatically and preventing
//! Han-unification glyph bleed between Korean, Japanese, and Simplified Chinese).
//! Prioritizes `CascadiaMono.ttf` / `consola.ttf` in `FontFamily::Monospace` for
//! razor-sharp code blocks.

#![allow(dead_code)]

use egui::{FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;

/// Coarse locale bucket used to prioritize the right CJK glyph set without Han bleed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocaleBucket {
    Korean,
    Japanese,
    SimplifiedChinese,
    Latin,
}

impl LocaleBucket {
    fn from_code(lang_code: &str) -> Self {
        let lower = lang_code.trim().to_ascii_lowercase();
        if lower.starts_with("ko") {
            Self::Korean
        } else if lower.starts_with("ja") {
            Self::Japanese
        } else if lower.starts_with("zh") {
            Self::SimplifiedChinese
        } else {
            Self::Latin
        }
    }

    /// Face index inside `NotoSansCJK-Regular.ttc` (0=JP, 1=KR, 2=SC, 3=TC).
    fn noto_ttc_index(self) -> u32 {
        match self {
            Self::Japanese => 0,
            Self::Korean | Self::Latin => 1,
            Self::SimplifiedChinese => 2,
        }
    }
}

/// Resolves the system Windows Fonts directory dynamically via `%WINDIR%\Fonts`.
fn windows_fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts")
}

/// Resolves the per-user Windows Fonts directory (`%LOCALAPPDATA%\Microsoft\Windows\Fonts`).
fn windows_user_fonts_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| {
        PathBuf::from(p)
            .join("Microsoft")
            .join("Windows")
            .join("Fonts")
    })
}

/// Returns true when `path` is Windows Yu Gothic, whose tall ascender box benefits from
/// a subtle downward baseline tweak to align cleanly with Segoe UI Latin glyphs.
fn is_yugothic_font(path: &std::path::Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().starts_with("yugoth"))
}

/// Attempts to read the first existing font file from `candidates` and inserts it into `fonts`.
fn load_first_available(
    fonts: &mut FontDefinitions,
    key: &str,
    candidates: &[PathBuf],
    ttc_index: u32,
) -> Option<String> {
    for path in candidates {
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(path) {
                let mut data = FontData::from_owned(bytes);
                data.index = ttc_index;
                if is_yugothic_font(path) {
                    data.tweak.y_offset_factor = 0.14;
                }
                fonts.font_data.insert(key.to_string(), data);
                return Some(key.to_string());
            }
        }
    }
    None
}

/// Configures proportional and monospace font fallback chains tailored to `lang_code`
/// (`"en"`, `"ko"`, `"ja"`, `"zh-CN"`, `"es"`).
///
/// Safe to call both on startup and dynamically whenever the user switches language in Settings.
pub fn configure_fonts(ctx: &egui::Context, lang_code: &str) {
    let bucket = LocaleBucket::from_code(lang_code);
    let mut fonts = FontDefinitions::default();

    let mut prop_prefix: Vec<String> = Vec::new();
    let mut mono_prefix: Vec<String> = Vec::new();

    if cfg!(target_os = "windows") {
        let sys_fonts = windows_fonts_dir();
        let user_fonts = windows_user_fonts_dir();

        // 1. Primary Latin UI font (~0.96 MB)
        if let Some(name) = load_first_available(
            &mut fonts,
            "os_ui_latin",
            &[sys_fonts.join("segoeui.ttf")],
            0,
        ) {
            prop_prefix.push(name);
        }

        // 2. Crisp code monospace font (CascadiaMono first, fallback Consolas)
        let mut mono_paths = Vec::new();
        if let Some(ref uf) = user_fonts {
            mono_paths.push(uf.join("CascadiaMono.ttf"));
        }
        mono_paths.push(sys_fonts.join("CascadiaMono.ttf"));
        mono_paths.push(sys_fonts.join("consola.ttf"));
        if let Some(name) = load_first_available(&mut fonts, "os_mono", &mono_paths, 0) {
            mono_prefix.push(name);
        }

        // 3. Locale-primary CJK font first (prevents Han-unification glyph bleed), followed
        //    by minimal secondary CJK fallback(s) so mixed-script UI labels (e.g. "简体中文",
        //    "한국어", "日本語" in Settings) never render tofu (`□`) in any locale.
        let primary_cjk: Vec<PathBuf> = match bucket {
            LocaleBucket::Korean | LocaleBucket::Latin => vec![
                sys_fonts.join("malgun.ttf"),
                sys_fonts.join("msyh.ttc"),
                sys_fonts.join("YuGothR.ttc"),
            ],
            LocaleBucket::Japanese => vec![
                sys_fonts.join("meiryo.ttc"),
                sys_fonts.join("YuGothR.ttc"),
                sys_fonts.join("msyh.ttc"),
            ],
            LocaleBucket::SimplifiedChinese => vec![
                sys_fonts.join("msyh.ttc"),
                sys_fonts.join("simhei.ttf"),
                sys_fonts.join("YuGothR.ttc"),
            ],
        };
        if let Some(name) = load_first_available(&mut fonts, "os_cjk_primary", &primary_cjk, 0) {
            prop_prefix.push(name);
        }

        let fallback_cjk: Vec<PathBuf> = match bucket {
            LocaleBucket::Korean | LocaleBucket::Latin => {
                vec![sys_fonts.join("msyh.ttc"), sys_fonts.join("simhei.ttf")]
            }
            LocaleBucket::Japanese | LocaleBucket::SimplifiedChinese => {
                vec![sys_fonts.join("malgun.ttf")]
            }
        };
        if let Some(name) = load_first_available(&mut fonts, "os_cjk_fallback", &fallback_cjk, 0) {
            prop_prefix.push(name);
        }

        // Japanese primary (YuGothR/Meiryo) + Korean fallback still lacks Simplified Chinese
        // glyphs like `简` (U+7B80) shown in the Settings language switcher.
        if bucket == LocaleBucket::Japanese {
            let sc = [sys_fonts.join("msyh.ttc"), sys_fonts.join("simhei.ttf")];
            if let Some(name) = load_first_available(&mut fonts, "os_cjk_sc", &sc, 0) {
                prop_prefix.push(name);
            }
        }
    } else if cfg!(target_os = "macos") {
        if let Some(name) = load_first_available(
            &mut fonts,
            "os_mono",
            &[
                PathBuf::from("/System/Library/Fonts/SFMono-Regular.otf"),
                PathBuf::from("/System/Library/Fonts/Menlo.ttc"),
            ],
            0,
        ) {
            mono_prefix.push(name);
        }

        let mac_cjk: Vec<PathBuf> = match bucket {
            LocaleBucket::Korean | LocaleBucket::Latin => vec![
                PathBuf::from("/System/Library/Fonts/AppleSDGothicNeo.ttc"),
                PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
            ],
            LocaleBucket::Japanese => vec![
                PathBuf::from("/System/Library/Fonts/Hiragino Sans GB.ttc"),
                PathBuf::from("/System/Library/Fonts/AppleSDGothicNeo.ttc"),
            ],
            LocaleBucket::SimplifiedChinese => vec![
                PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
                PathBuf::from("/System/Library/Fonts/Hiragino Sans GB.ttc"),
            ],
        };
        if let Some(name) = load_first_available(&mut fonts, "os_cjk_primary", &mac_cjk, 0) {
            prop_prefix.push(name);
        }
    } else {
        // Linux / BSD: prioritize JetBrains Mono / DejaVu Sans Mono + locale-specific Noto CJK
        if let Some(name) = load_first_available(
            &mut fonts,
            "os_mono",
            &[
                PathBuf::from("/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf"),
                PathBuf::from("/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf"),
                PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"),
                PathBuf::from("/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf"),
            ],
            0,
        ) {
            mono_prefix.push(name);
        }

        if let Some(name) = load_first_available(
            &mut fonts,
            "os_ui_latin",
            &[
                PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
                PathBuf::from("/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"),
            ],
            0,
        ) {
            prop_prefix.push(name);
        }

        let standalone_cjk: Vec<PathBuf> = match bucket {
            LocaleBucket::Korean | LocaleBucket::Latin => vec![
                PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansKR-Regular.otf"),
                PathBuf::from("/usr/share/fonts/noto-cjk/NotoSansKR-Regular.otf"),
            ],
            LocaleBucket::Japanese => vec![
                PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansJP-Regular.otf"),
                PathBuf::from("/usr/share/fonts/noto-cjk/NotoSansJP-Regular.otf"),
            ],
            LocaleBucket::SimplifiedChinese => vec![
                PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansSC-Regular.otf"),
                PathBuf::from("/usr/share/fonts/noto-cjk/NotoSansSC-Regular.otf"),
                PathBuf::from("/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc"),
            ],
        };

        if let Some(name) = load_first_available(&mut fonts, "os_cjk_primary", &standalone_cjk, 0) {
            prop_prefix.push(name);
        } else {
            // Fall back to NotoSansCJK-Regular.ttc with the exact locale face index
            let ttc_paths = [
                PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
                PathBuf::from("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"),
            ];
            if let Some(name) = load_first_available(
                &mut fonts,
                "os_cjk_ttc",
                &ttc_paths,
                bucket.noto_ttc_index(),
            ) {
                prop_prefix.push(name);
            }
        }
    }

    // Wire Proportional family: OS Latin UI -> Locale CJK -> egui defaults (emoji/symbols)
    if !prop_prefix.is_empty() {
        let prop = fonts.families.entry(FontFamily::Proportional).or_default();
        for (idx, name) in prop_prefix.iter().enumerate() {
            prop.insert(idx.min(prop.len()), name.clone());
        }
    }

    // Wire Monospace family: OS Mono (CascadiaMono/Consolas) -> egui default mono -> Locale CJK fallback
    {
        let mono = fonts.families.entry(FontFamily::Monospace).or_default();
        for (idx, name) in mono_prefix.iter().enumerate() {
            mono.insert(idx.min(mono.len()), name.clone());
        }
        for name in &prop_prefix {
            if !mono.contains(name) {
                mono.push(name.clone());
            }
        }
    }

    ctx.set_fonts(fonts);
}

/// Initializes fonts using the OS system locale (falling back to `"en"`).
pub fn setup_fonts(ctx: &egui::Context) {
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en".to_string());
    configure_fonts(ctx, &locale);
}

/// Compatibility alias for incremental migration.
pub fn install_cjk_fallback_fonts(ctx: &egui::Context) {
    setup_fonts(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_bucket_classification() {
        assert_eq!(LocaleBucket::from_code("ko"), LocaleBucket::Korean);
        assert_eq!(LocaleBucket::from_code("ko-KR"), LocaleBucket::Korean);
        assert_eq!(LocaleBucket::from_code("ja"), LocaleBucket::Japanese);
        assert_eq!(LocaleBucket::from_code("ja-JP"), LocaleBucket::Japanese);
        assert_eq!(
            LocaleBucket::from_code("zh-CN"),
            LocaleBucket::SimplifiedChinese
        );
        assert_eq!(
            LocaleBucket::from_code("zh_Hans"),
            LocaleBucket::SimplifiedChinese
        );
        assert_eq!(LocaleBucket::from_code("en"), LocaleBucket::Latin);
        assert_eq!(LocaleBucket::from_code("es"), LocaleBucket::Latin);
    }

    #[test]
    fn windows_fonts_dir_ends_with_fonts() {
        let dir = windows_fonts_dir();
        assert_eq!(
            dir.file_name().and_then(|s| s.to_str()),
            Some("Fonts"),
            "resolved path {dir:?} should end with Fonts"
        );
    }
}
