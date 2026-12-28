//! Full-width playback surface and calibrated seek ruler.
use crate::theme;
use egui::{Rect, Ui, Vec2, pos2, vec2};
pub(super) fn paint(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 16., super::material(false));
    ui.painter().rect_stroke(
        rect,
        16.,
        egui::Stroke::new(1., theme::glass(0.145)),
        egui::StrokeKind::Inside,
    );
}
pub(crate) fn ticks(ui: &Ui, rect: Rect, fraction: f32, hover: f32) {
    let cursor = rect.left() + fraction * rect.width();
    let p = ui.painter();
    let ink = theme::text();
    {
        let mut mesh = egui::Mesh::default();
        let count = ((rect.width() / 5.).floor() as usize).clamp(1, 360);
        for i in 0..=count {
            let x = rect.left() + rect.width() * i as f32 / count as f32;
            let h = if i % 10 == 0 {
                10.
            } else if i % 5 == 0 {
                7.
            } else {
                4.
            };
            let tick = Rect::from_center_size(pos2(x, rect.center().y), vec2(1.2, h + 3. * hover));
            let color = if x <= cursor { ink } else { theme::glass(0.30) };
            mesh.add_colored_rect(tick, color);
        }
        p.add(mesh);
    }
    p.rect_filled(
        Rect::from_center_size(
            pos2(cursor, rect.center().y),
            Vec2::new(2., 15. + hover * 3.),
        ),
        0.,
        theme::RED,
    );
}
