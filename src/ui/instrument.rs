//! ISO PHASE's hardware surfaces. State stays with App or the owning egui viewport.
use super::{Action, App, NpTab, Page, widgets};
use crate::{
    model::{Card, Target, Track},
    theme::{self, icon},
};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

fn surface() -> Color32 {
    super::console::material(false)
}
fn plate(ui: &Ui, r: Rect) {
    ui.painter().rect_filled(r, 4.0, surface());
    ui.painter().rect_stroke(
        r,
        4.0,
        Stroke::new(1.0, theme::glass(0.12)),
        egui::StrokeKind::Inside,
    );
}
fn mono(ui: &Ui, at: Pos2, text: &str, color: Color32) {
    ui.painter().text(
        at,
        Align2::LEFT_CENTER,
        text,
        FontId::monospace(12.0),
        color,
    );
}
fn key(
    ui: &Ui,
    r: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    active: bool,
) -> bool {
    let response = widgets::named(
        ui.interact(r, ui.scope_id().with(id), Sense::click()),
        label,
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand);
    let h = theme::anim_bool(ui.ctx(), response.id.with("lit"), response.hovered(), 0.14);
    let fill = if active {
        theme::text()
    } else {
        theme::glass(0.065 + h * 0.09)
    };
    ui.painter().rect_filled(
        r.shrink(if response.is_pointer_button_down_on() {
            1.5
        } else {
            0.0
        }),
        3.0,
        fill,
    );
    widgets::focus_ring(ui, &response, r, 3.0);
    response.clicked()
}
fn heading(ui: &Ui, r: Rect, title: &str, subtitle: &str) {
    let size = (r.width() * 0.105).clamp(23.0, 32.0).min(r.height() / 3.0);
    let g = widgets::galley_wrapped(ui, title, theme::bold(size), theme::text(), r.width(), 2);
    let y = r.center().y - g.size().y * 0.5 - 14.0;
    let bottom = y + g.size().y;
    ui.painter().galley(pos2(r.left(), y), g, theme::text());
    widgets::text_at(
        ui,
        pos2(r.left(), bottom + 6.0),
        subtitle,
        theme::regular(15.0),
        theme::text_dim(),
        r.width(),
    );
}
pub(super) fn activity(app: &mut App, ui: &mut Ui) {
    super::recap::refresh(app, ui.ctx());
    let Some(data) = app.recap.stats().filter(|v| v.songs > 0) else {
        return;
    };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    let label = crate::tr!("nav-recap");
    let resp = widgets::named(resp, label).on_hover_cursor(egui::CursorIcon::PointingHand);
    widgets::focus_ring(ui, &resp, r, 2.0);
    widgets::text_at(
        ui,
        r.min + vec2(0.0, 17.0),
        label,
        theme::semibold(14.0),
        theme::text(),
        130.0,
    );
    let days = &data.daily[data.daily.len().saturating_sub(30)..];
    let max = days.iter().copied().max().unwrap_or(1).max(1) as f32;
    let w = (r.width() - 150.0).max(1.0) / 30.0;
    for (i, v) in days.iter().rev().enumerate() {
        let h = 28.0 * (*v as f32 / max);
        let x = r.right() - (i + 1) as f32 * w;
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(x, r.bottom() - 10.0 - h), vec2(w * 0.72, h + 1.0)),
            0.0,
            if i == 0 {
                app.accent_color()
            } else {
                theme::glass(0.5)
            },
        );
    }
    if resp.clicked() {
        app.actions.push(Action::Go(Page::Recap));
    }
}
pub(super) fn feature(
    ui: &mut Ui,
    cards: &[&Card],
    acts: &mut Vec<Action>,
    accent: Color32,
    source: &str,
) {
    let w = ui.available_width();
    if cards.is_empty() || w < 390.0 {
        return;
    }
    let wide = w >= 980.0;
    let side = if wide {
        (w * 0.235).min(334.0)
    } else {
        (w * 0.31).min(254.0)
    };
    let (r, _) = ui.allocate_exact_size(vec2(w, side.max(199.0) + 24.0), Sense::hover());
    if !ui.is_rect_visible(r) {
        return;
    }
    let today = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400;
    let id = ui.scope_id().with(("edition", source, today));
    let start = today as usize % cards.len();
    let index = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(start) % cards.len();
    let card = cards[index];
    let art = Rect::from_center_size(pos2(r.left() + side / 2.0, r.center().y), Vec2::splat(side));
    let cut = if wide {
        r.right() - (w * 0.255).min(405.0)
    } else {
        r.right()
    };
    let block = Rect::from_min_max(
        pos2(art.right() + side * 0.41, r.top() + 12.0),
        pos2(cut - if wide { 22.0 } else { 0.0 }, r.bottom() - 12.0),
    );
    let open = super::console::hit(ui, art, id.with("cover"), &card.title);
    let h = theme::anim_bool(ui.ctx(), open.id.with("spin"), open.hovered(), 0.35)
        * theme::motion_amount();
    let progress =
        super::console::motion::replacement(ui.ctx(), id.with("edition-change"), id.with(index));
    let amount = (1. - progress) * theme::motion_amount();
    let center = art.center() + vec2(side * (0.33 + 0.04 * h - 0.08 * amount), 0.0);
    super::console::vinyl(ui, center, side * 0.47, accent, -0.55 + h * 0.6);
    let sleeve = art.translate(vec2(0., -2. * h));
    let px = (art.width() * ui.ctx().pixels_per_point()) as u32;
    super::cover_fade::dissolve(
        ui,
        id.with("daily-sleeve"),
        &card.thumbs,
        |a, b| a == b,
        |ui, thumbs| widgets::cover_px_shown(ui, sleeve, thumbs, 2., 1., px, false),
    );
    widgets::right_click_menu(&open)
        .show(|ui| widgets::card_menu_contents(ui, card, false, None, acts));
    let title = super::console::hit(
        ui,
        block.with_max_y(block.bottom() - 62.0),
        id.with("name"),
        &card.title,
    )
    .on_hover_text(&card.title);
    if open.clicked() || title.clicked() {
        acts.push(Action::Open(card.target.clone()));
    }
    mono(
        ui,
        block.min + vec2(0.0, 10.0),
        crate::tr!("signal-selection"),
        theme::text_dim(),
    );
    let d = (side * 0.21).clamp(42.0, 70.0);
    let mut metadata = ui.new_child(egui::UiBuilder::new().max_rect(block));
    metadata.multiply_opacity(0.35 + 0.65 * progress);
    heading(
        &metadata,
        block
            .translate(vec2(0., 5. * amount))
            .with_min_y(block.top() + 22.0)
            .with_max_y(block.bottom() - d - 6.0),
        &card.title,
        &card.subtitle,
    );
    let y = block.bottom() - d / 2.0;
    if super::console::round(
        ui,
        pos2(block.left() + d / 2.0, y),
        d,
        icon::PLAY,
        crate::tr!("ui-play"),
        id.with("play"),
        true,
    ) {
        acts.push(match &card.target {
            Target::Song(_) => Action::Open(card.target.clone()),
            _ => Action::PlayCollection(card.target.clone(), false),
        });
    }
    for (j, g, label) in [
        (0, icon::CHEVRON_LEFT, crate::tr!("ui-previous")),
        (1, icon::CHEVRON_RIGHT, crate::tr!("ui-next")),
    ] {
        let c = pos2(block.right() - 62.0 + 43.0 * j as f32, y);
        if super::console::round(ui, c, 36.0, g, label, id.with(j), false) {
            ui.data_mut(|d| d.insert_temp(id, (index + cards.len() + 2 * j - 1) % cards.len()));
        }
    }
    if wide {
        let p = ui.painter();
        p.vline(cut, art.y_range(), Stroke::new(1.0, theme::glass(0.15)));
        let rack = Rect::from_min_max(
            pos2(cut + 22.0, art.top()),
            art.right_bottom() + vec2(r.right() - art.right(), 0.0),
        );
        mono(
            ui,
            rack.min + vec2(0.0, 11.0),
            crate::tr!("signal-index"),
            theme::text_dim(),
        );
        let n = cards.len().min((side / 62.0).floor() as usize);
        let step = (rack.height() - 30.0) / n as f32;
        for j in 0..n {
            let k = (index + 1 + j) % cards.len();
            let c = cards[k];
            let row = Rect::from_min_size(
                rack.min + vec2(0.0, 30.0 + step * j as f32),
                vec2(rack.width(), step),
            );
            let b = super::console::hit(ui, row, id.with(("slot", j)), &c.title)
                .on_hover_text(&c.title);
            if b.clicked() {
                ui.data_mut(|d| d.insert_temp(id, k));
            }
            if b.hovered() {
                p.rect_filled(row, 3.0, theme::glass(0.06));
            }
            mono(
                ui,
                row.left_center(),
                &format!("{:02}", k + 1),
                theme::text_dim(),
            );
            let thumb = Rect::from_center_size(
                row.left_center() + vec2(51.0, 0.0),
                Vec2::splat((step - 12.0).min(46.0)),
            );
            widgets::paint_cover(ui, thumb, &c.thumbs, if c.round { 22.0 } else { 2.0 }, 1.0);
            let at = row.left_center() + vec2(86.0, -18.0);
            widgets::text_at(
                ui,
                at,
                &c.title,
                theme::semibold(14.0),
                theme::text(),
                row.width() - 90.0,
            );
            widgets::text_at(
                ui,
                at + vec2(0.0, 20.0),
                &c.subtitle,
                theme::regular(12.5),
                theme::text_dim(),
                row.width() - 90.0,
            );
        }
    }
    ui.painter().hline(
        r.x_range(),
        r.bottom() + 6.0,
        Stroke::new(1.0, theme::glass(0.15)),
    );
    ui.add_space(8.0);
}

pub(super) fn catalogue(
    ui: &mut Ui,
    c: &Card,
    n: usize,
    pin: Option<widgets::Side>,
    acts: &mut Vec<Action>,
) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
    if !ui.is_rect_visible(r) {
        return;
    }
    let resp = widgets::named(resp, &c.title).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter().rect_filled(r, 4.0, theme::glass(0.08));
    }
    widgets::focus_ring(ui, &resp, r, 4.0);
    mono(
        ui,
        r.left_center() + vec2(6.0, 0.0),
        &format!("{n:02}"),
        theme::text_dim(),
    );
    let img = Rect::from_center_size(r.left_center() + vec2(65.0, 0.0), Vec2::splat(48.0));
    widgets::paint_cover(ui, img, &c.thumbs, if c.round { 24.0 } else { 2.0 }, 1.0);
    widgets::text_at(
        ui,
        r.left_center() + vec2(105.0, -20.0),
        &c.title,
        theme::semibold(15.0),
        theme::text(),
        r.width() - 120.0,
    );
    widgets::text_at(
        ui,
        r.left_center() + vec2(105.0, 2.0),
        &c.subtitle,
        theme::regular(13.0),
        theme::text_dim(),
        r.width() - 120.0,
    );
    widgets::right_click_menu(&resp)
        .show(|ui| widgets::card_menu_contents(ui, c, false, pin, acts));
    if resp.clicked() {
        acts.push(Action::Open(c.target.clone()));
    }
}
pub(super) fn spectrum(app: &App, p: &egui::Painter, r: Rect) {
    if !app.spectrum_running || !p.clip_rect().intersects(r) {
        return;
    }
    let meter_width = 64.0;
    for (i, peak) in app.audio.status.channel_peaks().into_iter().enumerate() {
        let y = r.top() + 10.0 + i as f32 * 19.0;
        let x = r.right() - meter_width;
        p.text(
            pos2(x, y),
            Align2::LEFT_CENTER,
            if i == 0 { "L" } else { "R" },
            FontId::monospace(10.0),
            theme::text_dim(),
        );
        let count = (peak.sqrt() * 10.0).round() as usize;
        for j in 0..10 {
            let led = Rect::from_min_size(pos2(x + 13.0 + j as f32 * 5.0, y - 4.0), vec2(3.0, 8.0));
            let color = if j >= count {
                theme::glass(0.16)
            } else if j == 9 {
                app.accent_color()
            } else {
                theme::text()
            };
            p.rect_filled(led, 0.0, theme::with_alpha(color, app.matrix_power));
        }
    }
    let r = r.with_max_x(r.right() - meter_width - 10.0);
    let bands = app.audio.status.spectrum();
    let dx = r.width() / bands.len() as f32;
    for (i, v) in bands.iter().enumerate() {
        let n = (v.clamp(0.0, 1.0) * 12.0).round() as usize;
        if app.solid_bands {
            let h = v.clamp(0.0, 1.0) * r.height();
            let bar = Rect::from_min_size(
                pos2(r.left() + (i as f32 + 0.22) * dx, r.bottom() - h),
                vec2(dx * 0.56, h),
            );
            p.rect_filled(
                bar,
                1.0,
                theme::with_alpha(theme::text(), 0.75 * app.matrix_power),
            );
            continue;
        }
        for j in 0..n {
            let at = pos2(
                r.left() + (i as f32 + 0.5) * dx,
                r.bottom() - (j as f32 + 0.5) * r.height() / 12.0,
            );
            p.circle_filled(
                at,
                (dx * 0.34).min(r.height() / 32.0),
                if j >= 10 {
                    theme::with_alpha(app.accent_color(), app.matrix_power)
                } else {
                    theme::with_alpha(theme::text(), 0.78 * app.matrix_power)
                },
            );
        }
    }
}
pub(super) fn dial(app: &mut App, ui: &Ui, c: Pos2) {
    volume_dial(app, ui, c, 30.);
}
pub(super) fn volume_dial(app: &mut App, ui: &Ui, c: Pos2, radius: f32) {
    let r = Rect::from_center_size(c, Vec2::splat(2. * radius + 4.));
    let resp = ui
        .interact(r, ui.scope_id().with("dial"), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::ResizeVertical)
        .on_hover_text(crate::tr!("signal-dial"));
    let mut v = app.audio.volume();
    resp.widget_info(|| egui::WidgetInfo::slider(true, v as f64, crate::tr!("ui-volume")));
    if resp.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                resp.id,
                egui::EventFilter {
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
    }
    let step = if resp.dragged() {
        ui.input(|i| -i.pointer.delta().y / 155.0)
    } else if resp.hovered() && ui.input(|i| i.smooth_scroll_delta.y != 0.0) {
        super::autoscroll::wheel_y(ui) * app.volume_per_px()
    } else if resp.has_focus() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowUp) {
                0.025
            } else if i.key_pressed(egui::Key::ArrowDown) {
                -0.025
            } else {
                0.0
            }
        })
    } else {
        0.0
    };
    if step != 0.0 {
        v = (v + step).clamp(0.0, 1.0);
        app.audio.set_volume(v);
    }
    if resp.clicked() {
        if let Some(at) = resp
            .interact_pointer_pos()
            .filter(|p| p.distance(c) > radius * 0.66)
        {
            let d = at - c;
            app.audio
                .set_volume(((d.x.atan2(-d.y) + 2.4) / 4.8).clamp(0., 1.));
        } else {
            super::mini::toggle_mute(app, ui);
        }
    }
    v = app.audio.volume();
    let shown = super::console::motion::spring(
        ui.ctx(),
        resp.id.with("level"),
        v,
        super::console::motion::SNAPPY,
    )
    .clamp(0., 1.);
    widgets::focus_ring(ui, &resp, r, 4.0);
    let axis = |k: f32| Vec2::angled(4.8 * k - 2.4 - std::f32::consts::FRAC_PI_2);
    for i in 0..=24 {
        let k = i as f32 / 24.0;
        let d = axis(k);
        ui.painter().line_segment(
            [
                c + d * (radius - if i % 6 == 0 { 5. } else { 3. }),
                c + d * radius,
            ],
            Stroke::new(
                1.1,
                if k <= shown {
                    theme::text()
                } else {
                    theme::glass(0.2)
                },
            ),
        );
    }
    ui.painter().circle_stroke(
        c,
        radius - 7.,
        Stroke::new(1., theme::glass(if resp.hovered() { 0.4 } else { 0.15 })),
    );
    ui.painter()
        .circle_filled(c + axis(shown) * (radius - 5.), 2.1, app.accent_color());
    ui.painter().text(
        c,
        Align2::CENTER_CENTER,
        format!("{:.0}", 100.0 * v),
        FontId::monospace(if radius < 23. { 10. } else { 11.5 }),
        theme::text(),
    );
}
pub(super) fn modes(app: &mut App, ui: &Ui, r: Rect) -> Rect {
    let labels = [
        "Artwork",
        crate::tr!("signal-focus"),
        crate::tr!("signal-studio"),
    ];
    let w = (r.width() / 3.0).min(116.0);
    for (i, label) in labels.iter().enumerate() {
        let b = Rect::from_min_size(
            pos2(r.center().x + (i as f32 - 1.5) * w, r.top()),
            vec2(w - 3.0, 32.0),
        );
        let active = if i == 2 {
            app.np_tab == NpTab::Lyrics
        } else {
            app.np_tab == NpTab::Art && app.focus_deck == (i == 1)
        };
        if key(ui, b, ("deck-mode", i), label, active) {
            app.focus_deck = i == 1;
            app.np_tab = if i == 2 { NpTab::Lyrics } else { NpTab::Art };
        }
        ui.painter().text(
            b.center(),
            Align2::CENTER_CENTER,
            label,
            theme::semibold(12.0),
            if active {
                theme::on_text()
            } else {
                theme::text()
            },
        );
    }
    r.with_min_y(r.top() + 48.0)
}
// The sheet already has an interruptible transition clock. Use the same one for
// the sleeve. Convert the destination to screen coordinates before interpolation.
#[derive(Clone, Copy)]
pub(super) enum Sleeve {
    Artwork,
    Immersive,
    Studio,
}

#[derive(Clone, Copy)]
struct Travel {
    mode: u8,
    frame: u64,
    from: Rect,
    shown: Rect,
    since: f64,
}

// Only a change of mode starts a flight. Window resizing changes the destination
// without resetting the clock, and a second mode change starts where we are.
pub(super) fn shared_sleeve(ui: &Ui, target: Rect, mode: Sleeve) -> Rect {
    let mode = mode as u8;
    let t = ui
        .data(|d| d.get_temp::<f32>(egui::Id::unique("sheet-progress")))
        .unwrap_or(1.)
        .clamp(0., 1.);
    let ctx = ui.ctx();
    let frame = ctx.cumulative_frame_nr();
    let now = ui.input(|i| i.time);
    let key = egui::Id::unique("sleeve-travel");
    if !super::console::profile::decorative() {
        ui.data_mut(|d| d.remove::<Travel>(key));
        return target;
    }
    if t >= 1. {
        let (shown, running) = ui.data_mut(|d| {
            let at_rest = Travel {
                mode,
                frame,
                from: target,
                shown: target,
                since: f64::NEG_INFINITY,
            };
            let flight = d.get_temp_mut_or_insert_with(key, || at_rest);
            if flight.frame + 1 < frame {
                *flight = at_rest;
            }
            if flight.mode != mode {
                flight.mode = mode;
                flight.from = flight.shown;
                flight.since = now;
            }
            let k = super::console::motion::Curve::Emphasized
                .at(((now - flight.since) / theme::secs(super::console::motion::SHARED)) as f32);
            flight.frame = frame;
            flight.shown = flight.from.lerp_towards(&target, k);
            (flight.shown, k < 1.)
        });
        if running {
            ctx.request_repaint();
        }
        return shown;
    }
    let Some((frame, from)) = ui.data(|d| d.get_temp::<(u64, Rect)>(egui::Id::unique("dock-art")))
    else {
        return target;
    };
    let ctx = ui.ctx();
    if frame + 1 < ctx.cumulative_frame_nr() {
        return target;
    }
    let end = target.translate(vec2(0., -ctx.content_rect().height() * (1. - t)));
    target.lerp_towards(&from.lerp_towards(&end, t), theme::motion_amount().min(1.))
}
pub(super) fn studio(app: &mut App, ui: &mut Ui, r: Rect, track: &Track) {
    let side = (r.width() * 0.44).min(r.height() - 20.0);
    let mut art =
        Rect::from_center_size(pos2(r.left() + side / 2.0, r.center().y), Vec2::splat(side));
    let mut panel = r.with_min_x(art.right() + side * 0.17 + 20.0);
    if app.mirror_player {
        art = art.translate(vec2(r.width() - side, 0.0));
        panel = panel.translate(vec2(-side * 1.17 - 20.0, 0.0));
    }
    art = shared_sleeve(ui, art, Sleeve::Artwork);
    let spin = if !super::console::profile::decorative() || app.window_hidden {
        0.0
    } else {
        app.audio.status.position_smooth().as_secs_f32() * 0.17 * theme::motion_amount()
    };
    let dir = if app.mirror_player { -1.0 } else { 1.0 };
    super::console::vinyl(
        ui,
        art.center() + vec2(art.width() * 0.185 * dir, 0.0),
        art.width() * 0.476,
        app.accent_color(),
        spin,
    );
    super::cover_fade::show(ui, "studio", track, |ui, t| {
        widgets::paint_song_cover_shown(
            ui,
            art,
            t,
            3.0,
            (side * ui.ctx().pixels_per_point()) as u32,
        )
    });
    plate(ui, panel);
    let b = panel.shrink(20.0);
    let playing = app.playing();
    let accent = app.accent_color();
    ui.painter().circle_filled(
        b.min + vec2(4.0, 10.0),
        4.0,
        if playing { accent } else { theme::text_dim() },
    );
    mono(
        ui,
        b.min + vec2(18.0, 10.0),
        if playing {
            crate::tr!("signal-playing")
        } else {
            crate::tr!("signal-paused")
        },
        theme::text(),
    );
    let times = super::nowplaying::song_times(app, track);
    let time = format!(
        "{} / {}",
        super::fmt_time(times.0 as u32),
        super::fmt_time(times.1 as u32)
    );
    ui.painter().text(
        b.right_top() + vec2(0.0, 10.0),
        Align2::RIGHT_CENTER,
        time,
        FontId::monospace(12.0),
        theme::text_dim(),
    );
    let integrated = app.fullscreen
        || ui.ctx().content_rect().width() < 780.0
        || app.phone_plays()
        || app.tempo_on;
    let y = b.bottom() - 49.0;
    let hit = Rect::from_center_size(pos2(b.center().x, y - 50.0), vec2(b.width(), 26.0));
    if integrated {
        super::nowplaying::seek_line(app, ui, hit, ui.scope_id().with("deck-seek"), times, accent);
    } else if b.height() > 360.0 {
        super::console::digits(
            ui,
            b.min + vec2(0.0, 51.0),
            &super::fmt_time(times.0 as u32),
            5.0,
            accent,
        );
    }
    let grid = Rect::from_min_max(pos2(b.left(), y - 110.0), pos2(b.right(), y - 69.0));
    if app.visualizer && app.spectrum_running && ui.is_rect_visible(grid) {
        spectrum(app, ui.painter(), grid);
    } else if !playing {
        let p = ui.painter();
        let gap = if app.dense_matrix { 6.0 } else { 9.0 };
        for i in 0..(grid.width() / gap) as usize {
            for j in 0..4 {
                p.circle_filled(
                    grid.min + vec2(i as f32 * gap, j as f32 * gap),
                    1.5,
                    theme::glass(0.18),
                );
            }
        }
    }
    heading(
        ui,
        Rect::from_min_max(
            b.min
                + vec2(
                    0.0,
                    if !integrated && b.height() > 360.0 {
                        94.0
                    } else {
                        26.0
                    },
                ),
            pos2(
                b.right(),
                if app.visualizer {
                    grid.top()
                } else {
                    grid.bottom()
                },
            ),
        ),
        &track.title,
        &track.artist_line(),
    );
    if integrated {
        for (i, (g, label)) in [
            (icon::SKIP_BACK, crate::tr!("ui-previous")),
            (
                if playing { icon::PAUSE } else { icon::PLAY },
                if playing {
                    crate::tr!("ui-pause")
                } else {
                    crate::tr!("ui-play")
                },
            ),
            (icon::SKIP_FORWARD, crate::tr!("ui-next")),
        ]
        .iter()
        .enumerate()
        {
            let k = Rect::from_center_size(
                pos2(b.left() + 22.0 + 52.0 * i as f32, y),
                Vec2::splat(44.0),
            );
            if key(ui, k, ("transport", i), label, i == 1) {
                match i {
                    0 => app.prev(),
                    1 => app.actions.push(Action::TogglePlay),
                    _ => app.next(),
                }
            }
            widgets::icon_at(
                ui,
                k.center(),
                *g,
                19.0,
                if i == 1 {
                    theme::on_text()
                } else {
                    theme::text()
                },
            );
        }
    } else {
        let q = Rect::from_min_size(pos2(b.left(), y - 29.0), vec2(b.width(), 58.0));
        let next = app.queue.gapless_next(false, &app.hiding);
        let label = crate::tr!("signal-next");
        let resp = super::console::hit(ui, q, ui.scope_id().with("next-panel"), label);
        ui.painter().rect_filled(
            q,
            6.0,
            theme::glass(if resp.hovered() { 0.12 } else { 0.06 }),
        );
        mono(
            ui,
            q.min + vec2(12.0, 16.0),
            &label.to_uppercase(),
            theme::text_dim(),
        );
        widgets::text_at(
            ui,
            q.min + vec2(12.0, 28.0),
            next.map_or(crate::tr!("ui-queue"), |t| t.title.as_str()),
            theme::semibold(14.0),
            theme::text(),
            q.width() - 46.0,
        );
        widgets::icon_at(
            ui,
            q.right_center() - vec2(18.0, 0.0),
            icon::LIST_MUSIC,
            16.0,
            theme::text(),
        );
        if resp.clicked() {
            app.np_tab = NpTab::UpNext;
        }
    }
    if integrated && !app.phone_plays() {
        dial(app, ui, pos2(b.right() - 34.0, y));
    }
    widgets::text_at(
        ui,
        b.left_bottom() - vec2(0.0, 12.0),
        &super::pages::destination_label(app),
        FontId::monospace(11.5),
        theme::text_dim(),
        b.width(),
    );
}

/// Cover-centered presentation. Ring lengths only use the audio meter.
pub(super) fn immersive(app: &mut App, ui: &mut Ui, r: Rect, t: &Track) {
    let mid = r.center() - vec2(0.0, 45.0);
    let side = (r.height() - 135.0).min(r.width() * 0.62).max(90.0);
    let radius = side * 0.5;
    let accent = app.cover_accent();
    let p = ui.painter();
    for i in 0..9 {
        let d = radius + 10.0 + i as f32 * 7.5;
        p.circle_stroke(
            mid,
            d,
            Stroke::new(1.0, theme::with_alpha(accent, 0.32 - 0.024 * i as f32)),
        );
    }
    let running = app.spectrum_running;
    let levels = app.audio.status.spectrum();
    for i in 0..144 {
        let unit = Vec2::angled(i as f32 * std::f32::consts::TAU / 144.0);
        let h = if running {
            levels[i % levels.len()] * 26.0
        } else {
            0.0
        };
        let d = radius + 12.0;
        p.line_segment(
            [
                mid + unit * d,
                mid + unit * (d + h + if i % 6 == 0 { 10.0 } else { 3.0 }),
            ],
            Stroke::new(1.6, theme::glass(0.55)),
        );
    }
    let art = shared_sleeve(
        ui,
        Rect::from_center_size(mid, Vec2::splat(side)),
        Sleeve::Immersive,
    );
    super::cover_fade::show(ui, "immersive", t, |ui, track| {
        widgets::paint_song_cover_shown(
            ui,
            art,
            track,
            4.0,
            (side * ui.ctx().pixels_per_point()) as u32,
        )
    });
    let title = widgets::galley(
        ui,
        &t.title,
        theme::bold((r.width() * 0.044).clamp(26.0, 52.0)),
        theme::text(),
        r.width() - 20.0,
    );
    let y = r.bottom() - 44.0;
    ui.painter().galley(
        pos2(mid.x - title.size().x * 0.5, y - title.size().y * 0.5),
        title,
        theme::text(),
    );
    let artists = widgets::galley(
        ui,
        &t.artist_line(),
        theme::regular(16.0),
        theme::text_dim(),
        r.width() - 20.0,
    );
    ui.painter().galley(
        pos2(mid.x - artists.size().x * 0.5, r.bottom() - 13.0),
        artists,
        theme::text_dim(),
    );
}
