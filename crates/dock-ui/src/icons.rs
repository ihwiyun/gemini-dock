use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Response, Sense, Stroke, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Chat,
    Swarm,
    Skills,
    Plugins,
    Sun,
    Moon,
    Panel,
    Dock,
    Pin,
    Plus,
    Mic,
    SendUp,
    Code,
    Bug,
    Folder,
}

/// Renders a crisp 1.5px stroke vector icon inside a clickable button with dark-safe hover styling.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    icon_color: Color32,
    bg_fill: Color32,
    hover_fill: Color32,
    rounding: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() { hover_fill } else { bg_fill };
        ui.painter().rect_filled(rect, rounding, fill);
        let pad = size * 0.26;
        let icon_rect = rect.shrink(pad);
        paint_icon(ui.painter(), icon_rect, icon, icon_color);
    }
    resp
}

/// Paints a clean 1.5px stroke geometric vector icon directly with `egui::Painter` (zero tofu glyphs).
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = Stroke::new(1.5_f32, color);
    let c = rect.center();
    let w = rect.width();
    let h = rect.height();
    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    match icon {
        Icon::Chat => {
            let box_rect = Rect::from_min_max(pos2(l, t + h * 0.08), pos2(r, b - h * 0.18));
            painter.rect_stroke(box_rect, 3.0, s);
            painter.line_segment([pos2(l + w * 0.25, b - h * 0.18), pos2(l + w * 0.18, b)], s);
            painter.line_segment([pos2(l + w * 0.18, b), pos2(l + w * 0.45, b - h * 0.18)], s);
        }
        Icon::Swarm => {
            let rad = (w.min(h) * 0.15).max(2.0);
            let p1 = pos2(c.x, t + rad + 1.0);
            let p2 = pos2(l + rad + 1.0, b - rad - 1.0);
            let p3 = pos2(r - rad - 1.0, b - rad - 1.0);
            painter.line_segment([p1, p2], s);
            painter.line_segment([p1, p3], s);
            painter.line_segment([p2, p3], s);
            painter.circle_filled(p1, rad, color);
            painter.circle_filled(p2, rad, color);
            painter.circle_filled(p3, rad, color);
        }
        Icon::Skills => {
            // 4-point crisp vector sparkle
            let pts = [
                pos2(c.x, t),
                pos2(c.x + w * 0.14, c.y - h * 0.14),
                pos2(r, c.y),
                pos2(c.x + w * 0.14, c.y + h * 0.14),
                pos2(c.x, b),
                pos2(c.x - w * 0.14, c.y + h * 0.14),
                pos2(l, c.y),
                pos2(c.x - w * 0.14, c.y - h * 0.14),
                pos2(c.x, t),
            ];
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], s);
            }
        }
        Icon::Plugins => {
            // Two prongs + plug body
            painter.line_segment(
                [pos2(c.x - w * 0.2, t), pos2(c.x - w * 0.2, t + h * 0.3)],
                s,
            );
            painter.line_segment(
                [pos2(c.x + w * 0.2, t), pos2(c.x + w * 0.2, t + h * 0.3)],
                s,
            );
            let body = Rect::from_min_max(
                pos2(l + w * 0.15, t + h * 0.3),
                pos2(r - w * 0.15, b - h * 0.25),
            );
            painter.rect_stroke(body, 3.0, s);
            painter.line_segment([pos2(c.x, b - h * 0.25), pos2(c.x, b)], s);
        }
        Icon::Sun => {
            painter.circle_stroke(c, w * 0.24, s);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = ang.sin_cos();
                let p0 = Pos2::new(c.x + cos * w * 0.36, c.y + sin * h * 0.36);
                let p1 = Pos2::new(c.x + cos * w * 0.48, c.y + sin * h * 0.48);
                painter.line_segment([p0, p1], s);
            }
        }
        Icon::Moon => {
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let ang = -0.7 + (i as f32) * 0.44;
                    Pos2::new(c.x + ang.cos() * w * 0.38, c.y + ang.sin() * h * 0.38)
                })
                .collect();
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], s);
            }
        }
        Icon::Panel => {
            painter.rect_stroke(rect, 2.5, s);
            painter.line_segment([pos2(l + w * 0.62, t), pos2(l + w * 0.62, b)], s);
        }
        Icon::Dock => {
            painter.rect_stroke(rect, 2.5, s);
            painter.rect_filled(
                Rect::from_min_max(pos2(l + w * 0.62, t + 2.0), pos2(r - 2.0, b - 2.0)),
                1.5,
                color,
            );
        }
        Icon::Pin => {
            painter.circle_stroke(pos2(c.x, t + h * 0.3), w * 0.22, s);
            painter.line_segment([pos2(c.x, t + h * 0.52), pos2(c.x, b)], s);
        }
        Icon::Plus => {
            painter.line_segment([pos2(c.x, t + h * 0.15), pos2(c.x, b - h * 0.15)], s);
            painter.line_segment([pos2(l + w * 0.15, c.y), pos2(r - w * 0.15, c.y)], s);
        }
        Icon::Mic => {
            let cap =
                Rect::from_min_max(pos2(c.x - w * 0.18, t), pos2(c.x + w * 0.18, t + h * 0.58));
            painter.rect_stroke(cap, w * 0.18, s);
            painter.line_segment(
                [
                    pos2(c.x - w * 0.32, c.y + h * 0.12),
                    pos2(c.x - w * 0.32, b - h * 0.22),
                ],
                s,
            );
            painter.line_segment(
                [
                    pos2(c.x + w * 0.32, c.y + h * 0.12),
                    pos2(c.x + w * 0.32, b - h * 0.22),
                ],
                s,
            );
            painter.line_segment(
                [
                    pos2(c.x - w * 0.32, b - h * 0.22),
                    pos2(c.x + w * 0.32, b - h * 0.22),
                ],
                s,
            );
            painter.line_segment([pos2(c.x, b - h * 0.22), pos2(c.x, b)], s);
        }
        Icon::SendUp => {
            painter.line_segment([pos2(c.x, b - h * 0.1), pos2(c.x, t + h * 0.12)], s);
            painter.line_segment(
                [pos2(c.x - w * 0.3, t + h * 0.42), pos2(c.x, t + h * 0.12)],
                s,
            );
            painter.line_segment(
                [pos2(c.x + w * 0.3, t + h * 0.42), pos2(c.x, t + h * 0.12)],
                s,
            );
        }
        Icon::Code => {
            painter.line_segment(
                [pos2(l + w * 0.34, t + h * 0.25), pos2(l + w * 0.1, c.y)],
                s,
            );
            painter.line_segment(
                [pos2(l + w * 0.1, c.y), pos2(l + w * 0.34, b - h * 0.25)],
                s,
            );
            painter.line_segment(
                [pos2(r - w * 0.34, t + h * 0.25), pos2(r - w * 0.1, c.y)],
                s,
            );
            painter.line_segment(
                [pos2(r - w * 0.1, c.y), pos2(r - w * 0.34, b - h * 0.25)],
                s,
            );
        }
        Icon::Bug => {
            let body = Rect::from_min_max(
                pos2(c.x - w * 0.24, t + h * 0.25),
                pos2(c.x + w * 0.24, b - h * 0.12),
            );
            painter.rect_stroke(body, w * 0.22, s);
            painter.line_segment([pos2(l + w * 0.08, c.y), pos2(c.x - w * 0.24, c.y)], s);
            painter.line_segment([pos2(c.x + w * 0.24, c.y), pos2(r - w * 0.08, c.y)], s);
        }
        Icon::Folder => {
            painter.line_segment([pos2(l, t + h * 0.2), pos2(l + w * 0.38, t + h * 0.2)], s);
            painter.line_segment(
                [
                    pos2(l + w * 0.38, t + h * 0.2),
                    pos2(l + w * 0.48, t + h * 0.34),
                ],
                s,
            );
            let body = Rect::from_min_max(pos2(l, t + h * 0.34), pos2(r, b - h * 0.1));
            painter.rect_stroke(body, 2.0, s);
        }
    }
}
