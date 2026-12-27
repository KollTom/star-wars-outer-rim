use bevy_egui::egui;

#[derive(Clone, Copy, Debug)]
pub enum IconKind {
    Weapon,
    Shield,
    Droid,
    Ship,
    Galaxy,
    Map,
    Force,
    Intel,
    Comms,
    Lore,
    User,
    Plus,
    Settings,
    Home,
    Visor,
}

/// Draws a crisp 16px vector line icon (1.5px stroke) — zero emojis anywhere in the game.
pub fn draw_icon(painter: &egui::Painter, center: egui::Pos2, kind: IconKind, color: egui::Color32) {
    let s = egui::Stroke::new(1.5, color);
    let r = 6.2;
    let p = |dx: f32, dy: f32| egui::pos2(center.x + dx, center.y + dy);

    match kind {
        IconKind::Weapon => {
            // Angled lightsaber hilt & blade
            painter.line_segment([p(-5.5, 5.5), p(-1.5, 1.5)], egui::Stroke::new(2.2, color));
            painter.line_segment([p(-1.5, 1.5), p(5.5, -5.5)], s);
            painter.line_segment([p(-3.5, 0.5), p(0.5, 3.5)], s);
        }
        IconKind::Shield => {
            let pts = vec![p(0.0, -r), p(r * 0.85, -r * 0.45), p(r * 0.7, r * 0.35), p(0.0, r), p(-r * 0.7, r * 0.35), p(-r * 0.85, -r * 0.45)];
            painter.add(egui::Shape::closed_line(pts, s));
        }
        IconKind::Droid => {
            painter.circle_stroke(p(0.0, -0.8), 4.8, s);
            painter.circle_filled(p(0.0, -1.6), 1.4, color);
            painter.line_segment([p(-4.8, 3.8), p(4.8, 3.8)], s);
            painter.line_segment([p(0.0, -5.6), p(0.0, -7.2)], s);
        }
        IconKind::Ship => {
            let pts = vec![p(0.0, -r), p(r * 0.9, r * 0.65), p(0.0, r * 0.25), p(-r * 0.9, r * 0.65)];
            painter.add(egui::Shape::closed_line(pts, s));
        }
        IconKind::Galaxy => {
            painter.circle_stroke(center, r * 0.92, s);
            painter.circle_filled(center, 1.5, color);
            painter.line_segment([p(-r * 0.8, 0.0), p(r * 0.8, 0.0)], s);
            painter.circle_filled(p(3.5, -2.5), 1.2, color);
        }
        IconKind::Map => {
            let pts = vec![p(-5.5, -4.0), p(-1.8, -5.5), p(1.8, -4.0), p(5.5, -5.5), p(5.5, 4.0), p(1.8, 5.5), p(-1.8, 4.0), p(-5.5, 5.5)];
            painter.add(egui::Shape::closed_line(pts, s));
            painter.line_segment([p(-1.8, -5.5), p(-1.8, 4.0)], s);
            painter.line_segment([p(1.8, -4.0), p(1.8, 5.5)], s);
        }
        IconKind::Force => {
            let pts = vec![p(0.0, -r), p(r * 0.72, 0.0), p(0.0, r), p(-r * 0.72, 0.0)];
            painter.add(egui::Shape::closed_line(pts, s));
            painter.circle_filled(center, 1.4, color);
        }
        IconKind::Intel => {
            painter.circle_stroke(center, r * 0.88, s);
            painter.circle_stroke(center, 2.2, s);
            painter.line_segment([p(-r, 0.0), p(-3.5, 0.0)], s);
            painter.line_segment([p(3.5, 0.0), p(r, 0.0)], s);
        }
        IconKind::Comms => {
            painter.rect_stroke(egui::Rect::from_center_size(center, egui::vec2(8.0, 12.0)), 1.5, s, egui::StrokeKind::Inside);
            painter.line_segment([p(-2.0, 3.6), p(2.0, 3.6)], s);
        }
        IconKind::Lore => {
            painter.rect_stroke(egui::Rect::from_center_size(center, egui::vec2(10.0, 11.5)), 1.0, s, egui::StrokeKind::Inside);
            painter.line_segment([p(-2.8, -2.5), p(2.8, -2.5)], s);
            painter.line_segment([p(-2.8, 0.5), p(2.8, 0.5)], s);
            painter.line_segment([p(-2.8, 3.2), p(1.2, 3.2)], s);
        }
        IconKind::User => {
            painter.circle_stroke(p(0.0, -2.6), 2.8, s);
            painter.line_segment([p(-4.8, 5.2), p(-3.0, 2.0)], s);
            painter.line_segment([p(-3.0, 2.0), p(3.0, 2.0)], s);
            painter.line_segment([p(3.0, 2.0), p(4.8, 5.2)], s);
        }
        IconKind::Plus => {
            painter.line_segment([p(-5.0, 0.0), p(5.0, 0.0)], s);
            painter.line_segment([p(0.0, -5.0), p(0.0, 5.0)], s);
        }
        IconKind::Settings => {
            painter.circle_stroke(center, 3.2, s);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                painter.line_segment([p(a.cos() * 4.2, a.sin() * 4.2), p(a.cos() * 6.2, a.sin() * 6.2)], s);
            }
        }
        IconKind::Home => {
            painter.line_segment([p(-5.8, 0.0), p(0.0, -5.6)], s);
            painter.line_segment([p(0.0, -5.6), p(5.8, 0.0)], s);
            painter.rect_stroke(egui::Rect::from_min_max(p(-4.0, 0.0), p(4.0, 5.6)), 0.0, s, egui::StrokeKind::Inside);
        }
        IconKind::Visor => {
            let pts = vec![p(-6.0, -1.5), p(-3.0, -3.6), p(3.0, -3.6), p(6.0, -1.5), p(4.2, 2.6), p(0.0, 0.8), p(-4.2, 2.6)];
            painter.add(egui::Shape::closed_line(pts, s));
        }
    }
}
