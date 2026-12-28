//! Seconds at normal speed. The critically damped response keeps velocity when retargeted.
use crate::theme;
use egui::{Context, Id};
pub(crate) const PRESS: f32 = 0.09;
pub(crate) const HOVER: f32 = 0.14;
pub(crate) const CONTROL: f32 = 0.18;
pub(crate) const LAYOUT: f32 = 0.24;
pub(crate) const DRAWER: f32 = 0.30;
pub(crate) const PAGE: f64 = 0.26;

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
        .unwrap_or((target, 0., now));
    let (mut value, mut velocity) = if theme::anim_off() || theme::motion_amount() <= 0. {
        (target, 0.)
    } else if last == now {
        (x, v)
    } else {
        advance(x, v, target, dt, secs * theme::speed())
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
