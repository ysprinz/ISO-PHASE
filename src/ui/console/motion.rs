//! Seconds at normal speed. The critically damped response keeps velocity when retargeted.
use crate::theme;
use egui::{Context, Id};
pub(crate) const INSTANT: f32 = 0.06;
pub(crate) const PRESS: f32 = 0.08;
pub(crate) const HOVER: f32 = 0.12;
pub(crate) const ICON: f32 = 0.14;
pub(crate) const TOOLTIP: f32 = 0.14;
pub(crate) const TOGGLE: f32 = 0.16;
pub(crate) const MENU: f32 = 0.16;
pub(crate) const LAYOUT: f32 = 0.18;
pub(crate) const PAGE: f64 = 0.20;
pub(crate) const DRAWER: f32 = 0.24;
pub(crate) const SHARED: f64 = 0.30;
pub(crate) const STUDIO: f32 = 0.32;

// Critical damping, specified by time to 99% rather than per-frame coefficients.
pub(crate) const SNAPPY: f32 = ICON;
pub(crate) const PRECISION: f32 = LAYOUT;
pub(crate) const FLUID: f32 = DRAWER;

#[derive(Clone, Copy)]
pub(crate) enum Curve {
    Standard,
    Enter,
    Exit,
    Emphasized,
}
impl Curve {
    pub(crate) fn at(self, t: f32) -> f32 {
        if t <= 0. || t >= 1. {
            return t.clamp(0., 1.);
        }
        let (x1, y1, x2, y2) = match self {
            Self::Standard => (0.2, 0., 0., 1.),
            Self::Enter => (0.16, 1., 0.3, 1.),
            Self::Exit => (0.4, 0., 1., 1.),
            Self::Emphasized => (0.22, 1., 0.36, 1.),
        };
        let cubic = |s: f32, a: f32, b: f32| s * (3. * (1. - s) * ((1. - s) * a + s * b) + s * s);
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..12 {
            let mid = (lo + hi) * 0.5;
            if cubic(mid, x1, x2) < t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        cubic((lo + hi) * 0.5, y1, y2)
    }
}

#[test]
fn easing_is_bounded_and_monotone() {
    for curve in [
        Curve::Standard,
        Curve::Enter,
        Curve::Exit,
        Curve::Emphasized,
    ] {
        let mut last = 0.;
        for i in 0..=100 {
            let x = curve.at(i as f32 / 100.);
            assert!((last..=1.).contains(&x));
            last = x;
        }
        assert_eq!(last, 1.);
    }
}

// Painted above the already interactive shell. Any input dismisses it immediately.
pub(crate) fn startup(ctx: &Context, start: &mut Option<f64>, now: f64, accent: egui::Color32) {
    let Some(since) = *start else { return };
    let since = if since < 0. {
        *start = Some(now);
        now
    } else {
        since
    };
    let age = ((now - since) / theme::secs(0.4)) as f32;
    if !super::profile::decorative()
        || age >= 1.
        || ctx.input(|i| {
            i.pointer.any_down()
                || i.smooth_scroll_delta != egui::Vec2::ZERO
                || !i.keys_down.is_empty()
        })
    {
        *start = None;
        return;
    }
    let r = ctx.content_rect();
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::unique("signal-boot"),
    ));
    let opacity = 1. - Curve::Standard.at((age - 0.42) / 0.58);
    p.rect_filled(
        r,
        0.,
        egui::Color32::from_black_alpha((opacity * 255.) as u8),
    );
    let align = Curve::Emphasized.at(age / 0.48);
    let lit = Curve::Enter.at((age - 0.24) * 6.);
    let ink = theme::with_alpha(
        egui::Color32::WHITE,
        Curve::Enter.at((age - 0.18) * 5.) * opacity,
    );
    let mark = p.text(
        r.center() + egui::vec2(29., 0.),
        egui::Align2::CENTER_CENTER,
        crate::BRAND,
        theme::bold(34.),
        ink,
    );
    let origin = mark.left_center() - egui::vec2(56., 20.);
    phase_mark(
        &p,
        origin,
        40.,
        1. - align,
        theme::with_alpha(egui::Color32::WHITE, opacity * Curve::Enter.at(age * 8.)),
    );
    p.rect_filled(
        egui::Rect::from_min_size(
            mark.right_center() + egui::vec2(6., 6.),
            egui::Vec2::splat(6.),
        ),
        0.,
        theme::with_alpha(accent, opacity * lit),
    );
    ctx.request_repaint();
}
fn advance(x: f32, v: f32, target: f32, dt: f32, duration: f32) -> (f32, f32) {
    let w = 6.64 / duration;
    let decay = (-w * dt).exp();
    let d = x - target;
    let delta = (v + w * d) * dt;
    (target + (d + delta) * decay, (v - w * delta) * decay)
}
pub(crate) fn spring(ctx: &Context, id: Id, target: f32, secs: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let (x, v, last) = ctx
        .data(|d| d.get_temp::<(f32, f32, f64)>(id))
        .unwrap_or_else(|| {
            ctx.data_mut(|d| d.insert_temp(id, (target, 0_f32, now)));
            (target, 0., now)
        });
    if x == target && v == 0. {
        return target;
    }
    let (mut value, mut velocity) = if theme::anim_off() || theme::motion_amount() <= 0. {
        (target, 0.)
    } else if last == now {
        (x, v)
    } else {
        advance(x, v, target, dt, secs / theme::anim_speed())
    };
    if (value - target).abs() < 0.001 && velocity.abs() < 0.01 {
        value = target;
        velocity = 0.;
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, (value, velocity, now)));
    value
}
#[test]
fn damping_is_frame_rate_independent() {
    for fps in [30, 60, 120, 144] {
        let (mut x, mut v) = (0.0, 0.0);
        for _ in 0..fps {
            let (next, new_v) = advance(x, v, 1., 1. / fps as f32, LAYOUT);
            assert!(next >= x && next <= 1.);
            (x, v) = (next, new_v);
        }
        assert!((x - 1.).abs() < 0.0001);
    }
}

/// One bounded clock per surface. A new selection supersedes an unfinished change.
pub(crate) fn replacement(ctx: &Context, slot: Id, key: Id) -> f32 {
    let now = ctx.input(|i| i.time);
    let start = ctx.data_mut(|d| {
        let current = d.get_temp_mut_or_insert_with(slot, || (key, f64::NEG_INFINITY));
        if current.0 != key {
            *current = (key, now);
        }
        current.1
    });
    if !super::profile::decorative() {
        return 1.;
    }
    let t = Curve::Emphasized.at(((now - start) / theme::secs(LAYOUT as f64)) as f32);
    if t < 1. {
        ctx.request_repaint();
    }
    t
}

/// Each band is split into convex pieces at its bend.
pub(crate) fn phase_mark(
    p: &egui::Painter,
    at: egui::Pos2,
    side: f32,
    offset: f32,
    ink: egui::Color32,
) {
    let bands: &[(f32, &[(u8, u8)])] = &[
        (-8., &[(0, 0), (28, 0), (16, 12), (0, 12)]),
        (6., &[(0, 18), (18, 18), (22, 30), (0, 30)]),
        (6., &[(18, 18), (36, 0), (48, 0), (48, 4), (22, 30)]),
        (-5., &[(0, 36), (24, 36), (28, 48), (0, 48)]),
        (-5., &[(24, 36), (48, 12), (48, 28), (28, 48)]),
        (8., &[(36, 48), (48, 36), (48, 48)]),
    ];
    let mut mesh = egui::Mesh::default();
    for &(shift, points) in bands {
        let start = mesh.vertices.len() as u32;
        for &(x, y) in points {
            mesh.colored_vertex(
                at + egui::vec2(x as f32 + offset * shift, y as f32) * (side / 48.),
                ink,
            );
        }
        for j in 2..points.len() as u32 {
            mesh.add_triangle(start, start + j - 1, start + j);
        }
    }
    p.add(mesh);
}
