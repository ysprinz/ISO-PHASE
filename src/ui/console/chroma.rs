//! CHROMA uses the existing 64px artwork analysis and audio clock. The SVG is
//! parsed once, then all 60 strokes share a single mesh and a single timeline.
use super::super::{Action, App, fmt_time, nowplaying};
use crate::{art::Art, theme};
use egui::{Align2, Color32, Id, Pos2, Rect, Stroke, Ui, Vec2, pos2, vec2};
use std::{f32::consts::TAU, sync::OnceLock};

pub(super) const IVORY: Color32 = Color32::from_rgb(251, 247, 232);
pub(super) const OFFSET: f32 = 34.;
pub(super) const RADIUS: f32 = 25.;
pub(super) const HEIGHT: f32 = 60.;
const SCALE: f32 = RADIUS / 30.;
type Palette = [Color32; 3];

fn extract(art: &Art) -> Palette {
    // The backend has already removed transparent pixels, selected a vivid
    // hue and bounded luminance. Find the most common background bucket.
    let mut bins = [[0u32; 4]; 512];
    for p in art.rgba.chunks_exact(4).step_by(4) {
        let key = ((p[0] as usize >> 5) << 6) | ((p[1] as usize >> 5) << 3) | (p[2] as usize >> 5);
        let b = &mut bins[key];
        for j in 0..3 {
            b[j] += p[j] as u32;
        }
        b[3] += 1;
    }
    let b = bins.iter().max_by_key(|b| b[3]).unwrap();
    let c = |i: usize| (b[i] / b[3].max(1)) as u8;
    let dominant = Color32::from_rgb(c(0), c(1), c(2));
    let base = Color32::from_gray(10);
    let mix = theme::lerp_color;
    [
        mix(base, mix(art.accent, dominant, 0.35), 0.49),
        mix(base, mix(dominant, art.accent, 0.28), 0.28),
        mix(art.accent, IVORY, 0.59),
    ]
}

#[derive(Default)]
pub(super) struct Chroma {
    cache: std::collections::VecDeque<(String, Palette)>,
    fade: Option<(Palette, Palette, f64)>,
    drag: Option<(Id, f32)>,
}
impl Chroma {
    pub fn palette(&mut self, id: &str, art: Option<&Art>, now: f64, ui: &Ui) -> Palette {
        let fallback = [Color32::from_gray(55), Color32::from_gray(28), IVORY];
        let next = if let Some(art) = art {
            if let Some((_, colors)) = self.cache.iter().find(|(key, _)| key == id) {
                *colors
            } else {
                let colors = extract(art);
                self.cache.push_front((id.to_owned(), colors));
                self.cache.truncate(24);
                colors
            }
        } else if crate::covers::hidden() {
            self.fade = None;
            fallback
        } else {
            self.fade.map_or(fallback, |(_, to, _)| to)
        };
        let (from, to, start) = *self.fade.get_or_insert((next, next, now));
        let t = if theme::anim_off() {
            1.
        } else {
            theme::ease_in_out(((now - start) / 0.4).clamp(0., 1.) as f32)
        };
        let current = std::array::from_fn(|i| theme::lerp_color(from[i], to[i], t));
        if next != to {
            self.fade = Some((current, next, now));
            ui.ctx().request_repaint();
        } else if from != to && t < 1. {
            ui.ctx().request_repaint();
        }
        current
    }
}

pub(super) fn paint(ui: &Ui, r: Rect, k: f32, colors: Palette) {
    let radius = egui::lerp(HEIGHT / 2.0..=16., k).min(r.height() / 2.);
    let [a, b, accent] = colors;
    super::widgets::soft_shadow(ui, r, radius, 22., 0.48);
    // A strip across both semicircles and the flat middle. No offscreen blur.
    let mut mesh = egui::Mesh::default();
    for i in 0..=40 {
        let t = i as f32 / 40.;
        let x = if i < 12 {
            radius * (1. - (t / 0.3 * TAU / 4.).cos())
        } else if i > 28 {
            r.width() - radius + radius * ((t - 0.7) / 0.3 * TAU / 4.).sin()
        } else {
            radius + (r.width() - 2. * radius) * (t - 0.3) / 0.4
        };
        let d = (radius - x.min(r.width() - x)).max(0.);
        let inset = radius - (radius * radius - d * d).max(0.).sqrt();
        let f = x / r.width();
        let color = if f < 0.51 {
            theme::lerp_color(a, b, f / 0.51)
        } else {
            theme::lerp_color(b, Color32::from_gray(13), (f - 0.51) / 0.55)
        };
        let color = theme::with_alpha(color, 0.94);
        mesh.colored_vertex(pos2(r.left() + x, r.top() + inset), color);
        mesh.colored_vertex(pos2(r.left() + x, r.bottom() - inset), color);
        if i > 0 {
            let j = i * 2;
            mesh.add_triangle(j - 2, j - 1, j);
            mesh.add_triangle(j, j - 1, j + 1);
        }
    }
    ui.painter().add(mesh);
    ui.painter().rect_stroke(
        r,
        radius,
        Stroke::new(1., theme::with_alpha(accent, 0.13)),
        egui::StrokeKind::Inside,
    );
}

fn ticks() -> &'static [(Vec2, Vec2); 60] {
    static TICKS: OnceLock<[(Vec2, Vec2); 60]> = OnceLock::new();
    TICKS.get_or_init(|| {
        let mut lines = include_str!("../../../assets/iso-phase/precision-orbit.svg")
            .lines()
            .filter(|s| s.contains("<line "));
        std::array::from_fn(|_| {
            let mut nums = lines
                .next()
                .unwrap()
                .split('"')
                .skip(1)
                .step_by(2)
                .map(|s| s.parse::<f32>().unwrap());
            let mut point = || vec2(nums.next().unwrap(), nums.next().unwrap());
            (point(), point())
        })
    })
}

fn phase(d: Vec2) -> f32 {
    d.x.atan2(-d.y).rem_euclid(TAU) / TAU
}
fn direction(t: f32) -> Vec2 {
    let (s, c) = (t * TAU).sin_cos();
    vec2(s, -c)
}

pub(super) fn orbit(
    app: &mut App,
    ui: &mut Ui,
    c: Pos2,
    track: &crate::model::Track,
    accent: Color32,
    alpha: f32,
) {
    let key = Id::unique(&track.id);
    let (pos, total) = nowplaying::song_times(app, track);
    let (pointer, start, down, released) = ui.input(|i| {
        (
            i.pointer.interact_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
        )
    });
    let mouse = pointer.map(|p| p - c);
    let hovered = mouse.is_some_and(|v| (16.0..=RADIUS + 2.).contains(&v.length()))
        && ui.rect_contains_pointer(Rect::from_center_size(c, Vec2::splat(54.)));
    let drag = &mut app.horizon.chroma.drag;
    if drag.is_some_and(|(k, _)| k != key) || total <= 0. {
        *drag = None;
    }
    if hovered && total > 0. {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if start {
            *drag = Some((key, phase(mouse.unwrap())));
        }
    }
    if let Some((_, f)) = drag {
        if let Some(d) = mouse.filter(|d| d.length() > 9.) {
            *f = phase(d);
        }
        if released {
            app.actions.push(Action::Seek(*f * total));
        }
    }
    let fraction = drag.map_or_else(
        || {
            if total > 0. {
                (pos / total).clamp(0., 1.)
            } else {
                0.
            }
        },
        |(_, f)| f,
    );
    let painter = ui.painter();
    let mut mesh = egui::Mesh::default();
    mesh.reserve_vertices(480);
    mesh.reserve_triangles(360);
    let feather = 0.45 / ui.ctx().pixels_per_point().max(0.8);
    for (i, &(inner, outer)) in ticks().iter().enumerate() {
        let lit = (i as f32 + 1.) <= fraction * 60.;
        let ink = if lit {
            theme::with_alpha(accent, alpha)
        } else {
            theme::with_alpha(IVORY, 0.23 * alpha)
        };
        // Feather the two long edges by one physical pixel at any scale.
        let n = outer.normalized().rot90();
        let width = if i % 5 == 0 { 0.76 } else { 0.53 };
        let clear = Color32::TRANSPARENT;
        let j = i as u32 * 8;
        for (dx, color) in [
            (-width - feather, clear),
            (-width + feather, ink),
            (width - feather, ink),
            (width + feather, clear),
        ] {
            mesh.colored_vertex(c + inner * SCALE + n * dx, color);
            mesh.colored_vertex(c + outer * SCALE + n * dx, color);
        }
        for k in [j, j + 2, j + 4] {
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 2, k + 3);
        }
    }
    painter.add(mesh);
    let dot = c + direction(fraction) * 28. * SCALE;
    painter.circle_filled(dot, 3., theme::with_alpha(accent, 0.25 * alpha));
    painter.circle_filled(dot, 1.85, theme::with_alpha(Color32::WHITE, alpha));
    if (hovered || drag.is_some()) && total > 0. {
        let f = drag.map_or_else(|| mouse.map_or(fraction, phase), |(_, f)| f);
        let tip = Rect::from_center_size(c - vec2(0., 45.), vec2(84., 24.));
        let p = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("orbit-time"),
        ));
        p.rect_filled(tip, 10., Color32::from_gray(21));
        p.text(
            tip.center(),
            Align2::CENTER_CENTER,
            fmt_time((f * total).round() as u32),
            egui::FontId::monospace(12.),
            IVORY,
        );
    }
    if !down {
        *drag = None;
    }
}

#[test]
fn svg_clockwise_from_noon() {
    for (i, &(a, b)) in ticks().iter().enumerate() {
        assert!((b.length() - 29.).abs() < 0.001);
        assert!((a.length() - if i % 5 == 0 { 23. } else { 26. }).abs() < 0.001);
        let f = i as f32 / 60.;
        assert!((phase(b) - f).abs() < 0.0001);
        assert!((direction(f) * 29. - b).length() < 0.001);
    }
}

#[test]
fn dark_surface_even_on_white_covers() {
    let p = extract(&Art {
        rgba: vec![255; 64 * 64 * 4],
        accent: Color32::WHITE,
        brightness: 1.,
    });
    assert!(p[0].r() < 135 && p[1].r() < 85);
    assert!(p[2].r() > 200);
}
