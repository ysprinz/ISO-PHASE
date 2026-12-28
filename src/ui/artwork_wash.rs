//! Discover follows the queue, sampling a feed sleeve only while idle. The worker only receives
//! cached artwork bytes and never touches the playback or rendering threads.
use super::{App, Page};
use crate::{
    model::{self, ShelfKind},
    theme,
};
use crossbeam_channel::{Receiver, TryRecvError};
use egui::{Color32, ColorImage, Rect, TextureHandle, Ui, pos2};
use std::time::Duration;

#[derive(Default)]
pub(super) struct Wash {
    track: Option<String>,
    candidates: Vec<String>,
    pending: Option<Receiver<Option<ColorImage>>>,
    texture: Option<TextureHandle>,
    picked: bool,
    start: f64,
}

fn soft_cover(bytes: &[u8]) -> Option<ColorImage> {
    let source = image::load_from_memory(bytes).ok()?;
    let small = source
        .resize_to_fill(448, 448, image::imageops::FilterType::Triangle)
        .to_rgb8();
    let mut soft = image::imageops::blur(&small, 0.8);
    // Keep the white clock and navigation readable over pale sleeves.
    for pixel in soft.pixels_mut() {
        let [r, g, b] = pixel.0.map(f32::from);
        let luma = 0.213 * r + 0.715 * g + 0.072 * b;
        if luma > 156. {
            pixel.0 = pixel.0.map(|c| (c as f32 * 156. / luma) as u8);
        }
    }
    Some(ColorImage::from_rgb([448, 448], soft.as_raw()))
}

fn strength(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    (1. - k * k * (3. - 2. * k)) * (0.61 - 0.17 * k)
}

pub(super) fn discover(app: &mut App, ui: &Ui, r: Rect, now: f64) {
    if !matches!(app.page, Page::Home) || crate::covers::hidden() {
        if app.home_wash.picked {
            app.home_wash = Wash::default();
        }
        return;
    }
    if app.window_hidden || app.flat_bg {
        return;
    }
    // Replacing the receiver also discards a late image after a skip.
    let current = app.queue.current().filter(|t| !t.thumbs.is_empty());
    let state = &mut app.home_wash;
    if state.track.as_deref() != current.map(|t| t.id.as_str()) {
        *state = Wash::default();
        if let Some(t) = current {
            state.track = Some(t.id.clone());
            if let Some(url) = model::pick(&t.thumbs, 320) {
                state.candidates.push(model::sized(url, 320));
            }
            if let Some(url) = crate::backend::art_url(t) {
                state.candidates.push(url);
            }
            state.picked = true;
        }
    }
    if !state.picked
        && let Some(feed) = &app.home
        && !feed.shelves.is_empty()
    {
        let mut add = |thumbs: &[model::Thumb]| {
            if let Some(url) = model::pick(thumbs, 320) {
                let url = model::sized(url, 320);
                if !state.candidates.contains(&url) {
                    state.candidates.push(url);
                }
            }
        };
        for shelf in feed.shelves.iter().take(8) {
            match &shelf.kind {
                ShelfKind::Songs { tracks, .. } => {
                    for t in tracks.iter().take(12) {
                        add(&t.thumbs)
                    }
                }
                ShelfKind::Cards(cards) => {
                    for c in cards.iter().filter(|c| !c.round).take(12) {
                        add(&c.thumbs)
                    }
                }
            }
        }
        if !state.candidates.is_empty() {
            let i = getrandom::u64().unwrap_or_default() as usize % state.candidates.len();
            state.candidates.rotate_left(i);
            state.candidates.truncate(4);
            state.picked = true;
        }
    }
    let ctx = ui.ctx();
    if let Some(rx) = &state.pending {
        match rx.try_recv() {
            Ok(Some(image)) => {
                state.texture =
                    Some(ctx.load_texture("discover-wash", image, egui::TextureOptions::LINEAR));
                state.start = now;
                state.candidates.clear();
                state.pending = None;
            }
            Err(TryRecvError::Empty) => return,
            _ => state.pending = None,
        }
    }
    while state.texture.is_none()
        && let Some(url) = state.candidates.last()
    {
        match ctx.try_load_bytes(url) {
            Ok(egui::load::BytesPoll::Ready { bytes, .. }) => {
                state.candidates.pop();
                let (tx, rx) = crossbeam_channel::bounded(1);
                let wake = ctx.clone();
                if std::thread::Builder::new()
                    .name("discover-wash".into())
                    .spawn(move || {
                        if tx.send(soft_cover(&bytes)).is_ok() {
                            wake.request_repaint();
                        }
                    })
                    .is_ok()
                {
                    state.pending = Some(rx);
                    return;
                }
            }
            Ok(_) => {
                ctx.request_repaint_after(Duration::from_millis(120));
                return;
            }
            Err(_) => {
                state.candidates.pop();
            }
        }
    }
    let Some(tex) = &state.texture else { return };
    let fade = if !super::console::profile::decorative() {
        1.
    } else {
        super::console::motion::Curve::Standard
            .at(((now - state.start) / theme::secs(super::console::motion::SHARED)) as f32)
    };
    if fade < 1. {
        ctx.request_repaint();
    }
    let h = (r.height() * 0.62).clamp(265., 620.).min(r.height());
    let span = (h / r.width()).min(1.);
    let mut mesh = egui::Mesh::with_texture(tex.id());
    for j in 0..=20 {
        let t = j as f32 / 20.;
        let opacity = strength(t) * fade * if theme::light() { 0.46 } else { 1. };
        for side in 0..2 {
            let u = side as f32;
            mesh.vertices.push(egui::epaint::Vertex {
                pos: pos2(r.left() + u * r.width(), r.top() + t * h),
                uv: pos2(u, 0.32 * (1. - span) + span * t),
                color: Color32::from_white_alpha((255. * opacity * (0.72 + 0.28 * u)) as u8),
            });
        }
        if j > 0 {
            let n = (j - 1) * 2;
            mesh.add_triangle(n, n + 1, n + 2);
            mesh.add_triangle(n + 1, n + 3, n + 2);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

// A single opaque mesh replaces the flat Studio fill. No full-window blur pass.
pub(super) fn studio(app: &App, p: &egui::Painter, r: Rect) {
    let base = Color32::BLACK;
    if app.flat_bg
        || app.studio.prefs.eco
        || crate::covers::hidden()
        || app.art_uncovered
        || app.cover_colours().is_none()
    {
        p.rect_filled(r, 0., base);
        return;
    }
    let ink = if !super::console::profile::decorative() {
        app.accent
    } else {
        app.cover_accent()
    };
    let mut mesh = egui::Mesh::default();
    for j in 0..=12 {
        for i in 0..=16 {
            let (x, y) = (i as f32 / 16., j as f32 / 12.);
            let dx = if app.mirror_player { 1. - x } else { x };
            let radius = ((dx - 0.18).powi(2) * 1.15 + (y - 0.15).powi(2) * 0.73).sqrt();
            let weight = (1. - radius).max(0.).powi(2) * 0.46 + 0.105 * (1. - y);
            mesh.colored_vertex(
                pos2(r.left() + r.width() * x, r.top() + r.height() * y),
                theme::lerp_color(base, ink, weight),
            );
            if i > 0 && j > 0 {
                let k = j * 17 + i;
                mesh.add_triangle(k - 18, k - 17, k);
                mesh.add_triangle(k - 18, k, k - 1);
            }
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cover_fade_is_bounded_and_reaches_black() {
        let mut last = 1.;
        for i in 0..=100 {
            let a = strength(i as f32 / 100.);
            assert!((0.0..=last).contains(&a));
            last = a;
        }
        assert_eq!(last, 0.);
        assert!(soft_cover(b"invalid").is_none());
    }
}
