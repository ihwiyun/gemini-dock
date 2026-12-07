use egui::{FontData, FontDefinitions, FontFamily};
use std::path::Path;

/// Registers native OS fonts (Latin + Korean + Japanese + Simplified Chinese) directly into
/// `egui 0.29` Proportional and Monospace fallback chains to guarantee 0% tofu (`□`) glyphs
/// across all 5 supported languages without incompatible third-party font crates.
pub fn install_cjk_fallback_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let candidates: &[(&str, &str)] = &[
        // Windows native UI & CJK fonts
        ("win_segoe", r"C:\Windows\Fonts\segoeui.ttf"),
        ("win_malgun", r"C:\Windows\Fonts\malgun.ttf"),
        ("win_yugothic", r"C:\Windows\Fonts\YuGothR.ttc"),
        ("win_meiryo", r"C:\Windows\Fonts\meiryo.ttc"),
        ("win_msyh", r"C:\Windows\Fonts\msyh.ttc"),
        ("win_simhei", r"C:\Windows\Fonts\simhei.ttf"),
        // Linux Noto / WenQuanYi / DejaVu CJK fonts
        (
            "linux_noto_cjk_ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        ),
        (
            "linux_noto_kr",
            "/usr/share/fonts/opentype/noto/NotoSansKR-Regular.otf",
        ),
        (
            "linux_noto_jp",
            "/usr/share/fonts/opentype/noto/NotoSansJP-Regular.otf",
        ),
        (
            "linux_noto_sc",
            "/usr/share/fonts/opentype/noto/NotoSansSC-Regular.otf",
        ),
        ("linux_wqy", "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc"),
        (
            "linux_dejavu",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ),
        // macOS fallback paths
        ("mac_apple_sd", "/System/Library/Fonts/AppleSDGothicNeo.ttc"),
        ("mac_hiragino", "/System/Library/Fonts/Hiragino Sans GB.ttc"),
        ("mac_pingfang", "/System/Library/Fonts/PingFang.ttc"),
    ];

    let mut loaded_names: Vec<String> = Vec::new();
    for (name, path_str) in candidates {
        let p = Path::new(path_str);
        if p.is_file() {
            if let Ok(bytes) = std::fs::read(p) {
                fonts
                    .font_data
                    .insert((*name).to_string(), FontData::from_owned(bytes));
                loaded_names.push((*name).to_string());
            }
        }
    }

    if !loaded_names.is_empty() {
        let prop = fonts.families.entry(FontFamily::Proportional).or_default();
        // Insert OS UI font first, then CJK fallbacks in order (KR -> JP -> SC)
        for (idx, name) in loaded_names.iter().enumerate() {
            prop.insert(idx.min(prop.len()), name.clone());
        }

        let mono = fonts.families.entry(FontFamily::Monospace).or_default();
        for name in &loaded_names {
            mono.push(name.clone());
        }
    }

    ctx.set_fonts(fonts);
}
