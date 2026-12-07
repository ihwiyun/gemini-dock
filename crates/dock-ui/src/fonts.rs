use egui::{FontData, FontDefinitions, FontFamily};
use std::path::Path;

/// Automatically detects and registers a system Korean font (`malgun.ttf` on Windows,
/// Noto Sans CJK / NanumGothic on Linux) so Korean text renders crisply without tofu boxes.
pub fn configure_korean_fonts(ctx: &egui::Context) -> Option<String> {
    #[cfg(target_os = "windows")]
    const CANDIDATES: &[&str] = &[
        "C:\\Windows\\Fonts\\malgun.ttf",
        "C:\\Windows\\Fonts\\malgunbd.ttf",
        "C:\\Windows\\Fonts\\gulim.ttc",
    ];

    #[cfg(target_os = "linux")]
    const CANDIDATES: &[&str] = &[
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansKR-Regular.ttf",
        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
    ];

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    const CANDIDATES: &[&str] = &["/System/Library/Fonts/AppleSDGothicNeo.ttc"];

    for path_str in CANDIDATES {
        let path = Path::new(path_str);
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(path) {
                let mut fonts = FontDefinitions::default();
                let font_name = "korean_system_font".to_string();
                fonts
                    .font_data
                    .insert(font_name.clone(), FontData::from_owned(bytes));
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, font_name.clone());
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .push(font_name);
                ctx.set_fonts(fonts);
                return Some((*path_str).to_string());
            }
        }
    }
    None
}
