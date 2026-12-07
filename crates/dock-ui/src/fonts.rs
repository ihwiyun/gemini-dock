use egui::{FontData, FontDefinitions, FontFamily};
use std::path::Path;

/// Configures `egui-phosphor` vector icons + Korean proportional font (Pretendard / Malgun Gothic / Noto CJK)
/// + monospace code font (JetBrains Mono / Cascadia Mono / Consolas).
pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);

    #[cfg(target_os = "windows")]
    const PROPORTIONAL_CANDIDATES: &[&str] = &[
        "C:\\Windows\\Fonts\\Pretendard-Regular.ttf",
        "C:\\Windows\\Fonts\\PretendardVariable.ttf",
        "C:\\Windows\\Fonts\\malgun.ttf",
        "C:\\Windows\\Fonts\\gulim.ttc",
    ];
    #[cfg(target_os = "linux")]
    const PROPORTIONAL_CANDIDATES: &[&str] = &[
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
    ];
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    const PROPORTIONAL_CANDIDATES: &[&str] = &["/System/Library/Fonts/AppleSDGothicNeo.ttc"];

    for path_str in PROPORTIONAL_CANDIDATES {
        let path = Path::new(path_str);
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(path) {
                let name = "korean_ui_font".to_string();
                fonts
                    .font_data
                    .insert(name.clone(), FontData::from_owned(bytes));
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, name.clone());
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .push(name);
                break;
            }
        }
    }

    #[cfg(target_os = "windows")]
    const MONO_CANDIDATES: &[&str] = &[
        "C:\\Windows\\Fonts\\JetBrainsMono-Regular.ttf",
        "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
    ];
    #[cfg(target_os = "linux")]
    const MONO_CANDIDATES: &[&str] = &[
        "/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ];
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    const MONO_CANDIDATES: &[&str] = &["/System/Library/Fonts/SFNSMono.ttf"];

    for path_str in MONO_CANDIDATES {
        let path = Path::new(path_str);
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(path) {
                let name = "code_mono_font".to_string();
                fonts
                    .font_data
                    .insert(name.clone(), FontData::from_owned(bytes));
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, name);
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}
