use crate::theme::Palette;
use egui::{RichText, Rounding, Stroke, Ui};

/// Renders Gemini-web-style structured markdown (headings, fenced code blocks with 1-click copy,
/// bullet lists, and inline emphasis) without heavy external markdown dependencies.
pub fn render_rich_markdown(ui: &mut Ui, text: &str, p: &Palette) {
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();

    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if in_code {
                render_code_card(ui, &code_lang, &code_buf, p);
                code_lang.clear();
                code_buf.clear();
                in_code = false;
            } else {
                in_code = true;
                code_lang = rest.trim().to_string();
            }
            continue;
        }

        if in_code {
            if !code_buf.is_empty() {
                code_buf.push('\n');
            }
            code_buf.push_str(line);
            continue;
        }

        if trimmed.is_empty() {
            ui.add_space(4.0);
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            ui.add_space(4.0);
            ui.label(RichText::new(h).size(13.5).strong().color(p.text_primary));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            ui.add_space(6.0);
            ui.label(RichText::new(h).size(15.0).strong().color(p.text_primary));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            ui.add_space(6.0);
            ui.label(RichText::new(h).size(16.5).strong().color(p.text_primary));
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("•").color(p.accent));
                render_inline_spans(ui, item, p);
            });
        } else {
            render_inline_spans(ui, line, p);
        }
    }

    if in_code && !code_buf.is_empty() {
        render_code_card(ui, &code_lang, &code_buf, p);
    }
}

fn render_inline_spans(ui: &mut Ui, line: &str, p: &Palette) {
    if !line.contains("**") {
        ui.label(RichText::new(line).size(13.0).color(p.text_primary));
        return;
    }

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (idx, part) in line.split("**").enumerate() {
            if part.is_empty() {
                continue;
            }
            if idx % 2 == 1 {
                ui.label(
                    RichText::new(part)
                        .size(13.0)
                        .strong()
                        .color(p.text_primary),
                );
            } else {
                ui.label(RichText::new(part).size(13.0).color(p.text_primary));
            }
        }
    });
}

fn render_code_card(ui: &mut Ui, lang: &str, code: &str, p: &Palette) {
    ui.add_space(4.0);
    egui::Frame::none()
        .fill(p.code_bg)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let label = if lang.is_empty() { "code" } else { lang };
                ui.label(RichText::new(label).size(10.5).color(p.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new("복사").size(10.5).color(p.text_secondary))
                        .clicked()
                    {
                        ui.output_mut(|o| o.copied_text = code.to_string());
                    }
                });
            });
            ui.add_space(2.0);
            egui::ScrollArea::horizontal()
                .id_salt(code.len())
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(code)
                            .monospace()
                            .size(11.5)
                            .color(p.text_primary),
                    );
                });
        });
    ui.add_space(4.0);
}
