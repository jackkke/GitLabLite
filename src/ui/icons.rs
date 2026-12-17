use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

/// Minimal vector icon set painted with egui primitives (no emoji/icon font needed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Folder,
    FolderOpen,
    Project,
    Copy,
    Refresh,
    Key,
    Theme,
    Language,
    Disconnect,
}

fn p(rect: Rect, fx: f32, fy: f32) -> Pos2 {
    pos2(rect.left() + rect.width() * fx, rect.top() + rect.height() * fy)
}

fn rect_outline(painter: &Painter, x0: f32, y0: f32, x1: f32, y1: f32, rect: Rect, stroke: Stroke) {
    let a = p(rect, x0, y0);
    let b = p(rect, x1, y0);
    let c = p(rect, x1, y1);
    let d = p(rect, x0, y1);
    painter.line_segment([a, b], stroke);
    painter.line_segment([b, c], stroke);
    painter.line_segment([c, d], stroke);
    painter.line_segment([d, a], stroke);
}

pub fn draw(painter: &Painter, rect: Rect, kind: IconKind, color: Color32) {
    let stroke = Stroke::new(1.4_f32, color);
    match kind {
        IconKind::Folder => {
            // Folder body with a tab.
            let body = Rect::from_min_max(p(rect, 0.08, 0.28), p(rect, 0.92, 0.86));
            painter.rect_filled(body, egui::CornerRadius::same(2), color);
            let tab = Rect::from_min_max(p(rect, 0.08, 0.16), p(rect, 0.46, 0.34));
            painter.rect_filled(tab, egui::CornerRadius::same(1), color);
        }
        IconKind::FolderOpen => {
            let body = Rect::from_min_max(p(rect, 0.08, 0.32), p(rect, 0.92, 0.86));
            painter.rect_filled(body, egui::CornerRadius::same(2), color);
            let flap = vec![p(rect, 0.18, 0.46), p(rect, 0.96, 0.46), p(rect, 0.88, 0.90), p(rect, 0.08, 0.90)];
            painter.add(Shape::convex_polygon(flap, color, Stroke::NONE));
        }
        IconKind::Project => {
            rect_outline(painter, 0.14, 0.40, 0.86, 0.88, rect, stroke);
            painter.rect_filled(
                Rect::from_min_max(p(rect, 0.08, 0.18), p(rect, 0.92, 0.44)),
                egui::CornerRadius::same(2),
                color,
            );
            painter.line_segment([p(rect, 0.26, 0.62), p(rect, 0.74, 0.62)], stroke);
            painter.line_segment([p(rect, 0.26, 0.74), p(rect, 0.60, 0.74)], stroke);
        }
        IconKind::Copy => {
            rect_outline(painter, 0.12, 0.12, 0.64, 0.64, rect, stroke);
            rect_outline(painter, 0.36, 0.36, 0.88, 0.88, rect, stroke);
        }
        IconKind::Refresh => {
            painter.circle_stroke(p(rect, 0.5, 0.5), rect.width() * 0.34, stroke);
            // Arrow head
            painter.line_segment([p(rect, 0.80, 0.34), p(rect, 0.82, 0.56)], stroke);
            painter.line_segment([p(rect, 0.80, 0.34), p(rect, 0.60, 0.38)], stroke);
        }
        IconKind::Key => {
            painter.circle_stroke(p(rect, 0.30, 0.38), rect.width() * 0.20, stroke);
            painter.line_segment([p(rect, 0.44, 0.52), p(rect, 0.86, 0.88)], stroke);
            painter.line_segment([p(rect, 0.68, 0.72), p(rect, 0.78, 0.62)], stroke);
            painter.line_segment([p(rect, 0.78, 0.82), p(rect, 0.88, 0.72)], stroke);
        }
        IconKind::Theme => {
            // Sun
            painter.circle_stroke(p(rect, 0.5, 0.5), rect.width() * 0.20, stroke);
            let c = p(rect, 0.5, 0.5);
            let r0 = rect.width() * 0.30;
            let r1 = rect.width() * 0.42;
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)] {
                let a = pos2(c.x + dx * r0, c.y + dy * r0);
                let b = pos2(c.x + dx * r1, c.y + dy * r1);
                painter.line_segment([a, b], stroke);
            }
        }
        IconKind::Language => {
            painter.circle_stroke(p(rect, 0.5, 0.5), rect.width() * 0.36, stroke);
            painter.line_segment([p(rect, 0.14, 0.5), p(rect, 0.86, 0.5)], stroke);
            painter.line_segment([p(rect, 0.5, 0.14), p(rect, 0.5, 0.86)], stroke);
            // curved-ish latitude lines
            painter.line_segment([p(rect, 0.24, 0.30), p(rect, 0.76, 0.30)], stroke);
            painter.line_segment([p(rect, 0.24, 0.70), p(rect, 0.76, 0.70)], stroke);
        }
        IconKind::Disconnect => {
            rect_outline(painter, 0.12, 0.20, 0.52, 0.84, rect, stroke);
            painter.line_segment([p(rect, 0.46, 0.52), p(rect, 0.90, 0.52)], stroke);
            painter.line_segment([p(rect, 0.74, 0.34), p(rect, 0.90, 0.52)], stroke);
            painter.line_segment([p(rect, 0.74, 0.70), p(rect, 0.90, 0.52)], stroke);
        }
    }
}

/// Draw the simplified GitLabLite brand mark (abstract tanuki face).
pub fn draw_logo(ui: &mut egui::Ui, size: f32, color: Color32, bg: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    // Rounded backdrop
    painter.rect_filled(rect, egui::CornerRadius::same(10), bg);
    // Ears + face
    let ears = vec![
        vec![p(rect, 0.18, 0.44), p(rect, 0.20, 0.16), p(rect, 0.44, 0.30)],
        vec![p(rect, 0.56, 0.30), p(rect, 0.80, 0.16), p(rect, 0.82, 0.44)],
    ];
    for ear in ears {
        painter.add(Shape::convex_polygon(ear, color, Stroke::NONE));
    }
    let face = vec![
        p(rect, 0.16, 0.46),
        p(rect, 0.84, 0.46),
        p(rect, 0.72, 0.78),
        p(rect, 0.50, 0.88),
        p(rect, 0.28, 0.78),
    ];
    painter.add(Shape::convex_polygon(face, color, Stroke::NONE));
    // Eyes/nose in backdrop color
    for (x, y) in [(0.36, 0.54), (0.62, 0.54)] {
        painter.circle_filled(p(rect, x, y), size * 0.045, bg);
    }
    painter.circle_filled(p(rect, 0.50, 0.66), size * 0.04, bg);
}
