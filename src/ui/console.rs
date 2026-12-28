//! Spatial primitives shared by the workspace, archive and player.
use super::{Action, App, LibTab, Page, widgets};
use crate::theme::{self, icon};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

pub(super) fn material(raised: bool) -> Color32 {
    match (theme::light(), raised) {
        (true, true) => Color32::from_rgb(211, 210, 204),
        (true, false) => Color32::from_rgb(231, 230, 225),
        (false, true) => Color32::from_gray(27),
        (false, false) => Color32::from_gray(17),
    }
}
pub(super) fn hit(ui: &Ui, r: Rect, id: egui::Id, label: &str) -> egui::Response {
    let response = widgets::named(ui.interact(r, id, Sense::click()), label)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    widgets::focus_ring(ui, &response, r, 5.0);
    response
}
pub(super) fn round(
    ui: &Ui,
    c: Pos2,
    d: f32,
    glyph: char,
    label: &str,
    id: egui::Id,
    primary: bool,
) -> bool {
    let r = Rect::from_center_size(c, Vec2::splat(d));
    let b = hit(ui, r, id, label).on_hover_text(label);
    let h = theme::anim_bool(ui.ctx(), id.with("hot"), b.hovered(), 0.14);
    let p = theme::anim_bool(
        ui.ctx(),
        id.with("down"),
        b.is_pointer_button_down_on(),
        0.09,
    );
    let radius = d * 0.5 + (h - 2.0 * p) * theme::motion_amount();
    ui.painter().circle_filled(
        c,
        radius,
        if primary {
            theme::text()
        } else {
            theme::glass(0.075 + 0.085 * h)
        },
    );
    widgets::icon_at(
        ui,
        c,
        glyph,
        d * 0.42,
        if primary {
            theme::on_text()
        } else {
            theme::text()
        },
    );
    b.clicked()
}
pub(super) fn dock(app: &mut App, ui: &mut Ui) {
    let r = ui.max_rect();
    let c = r.center().x;
    let a = app.accent_color();
    let id = ui.scope_id().with("dock");
    let buttons = [
        (icon::RADIO, crate::tr!("signal-discover"), Page::Home),
        (icon::COMPASS, crate::tr!("nav-explore"), Page::Explore),
        (
            icon::LIBRARY,
            crate::tr!("nav-library"),
            Page::Library(LibTab::Playlists),
        ),
        (
            icon::HEART,
            crate::tr!("nav-liked-songs"),
            Page::Library(LibTab::Songs),
        ),
        (
            icon::HISTORY,
            crate::tr!("nav-history"),
            Page::Library(LibTab::History),
        ),
        (icon::CHART, crate::tr!("nav-recap"), Page::Recap),
        (icon::SETTINGS, crate::tr!("settings-title"), Page::Settings),
    ];
    let size = ((r.height() - 92.0) / 8.0).clamp(26.0, 52.0);
    let top = (r.center().y - 4.0 * size).max(r.top() + 46.0);
    let body = Rect::from_center_size(
        pos2(c, top + size * 4.0),
        vec2(size + 10.0, 8.0 * size + 14.0),
    );
    ui.painter().rect_filled(body, 30.0, material(false));
    ui.painter().rect_stroke(
        body,
        30.0,
        Stroke::new(1.0, theme::glass(0.12)),
        egui::StrokeKind::Inside,
    );
    let b = Rect::from_center_size(pos2(c, r.top() + 23.0), Vec2::splat(36.0));
    let resp = ui.interact(b, id.with("expand"), Sense::click());
    super::shell::sidebar_button(app, ui, b, resp);
    for (i, (g, label, page)) in buttons.into_iter().enumerate() {
        let center = pos2(c, top + size * (i as f32 + 0.5));
        let rr = Rect::from_center_size(center, Vec2::splat(size - 2.0));
        let response = hit(ui, rr, id.with(i), label).on_hover_text(label);
        let active = if app.settings_open {
            page == Page::Settings
        } else {
            page == app.page
                || (i == 2
                    && matches!(app.page,Page::Library(t) if !matches!(t,LibTab::History|LibTab::Songs)))
        };
        let k = theme::anim_bool(ui.ctx(), response.id.with("sel"), active, 0.22).clamp(0.0, 1.0);
        let h = theme::anim_bool(ui.ctx(), response.id.with("h"), response.hovered(), 0.14);
        let rad = size * 0.4
            - if response.is_pointer_button_down_on() {
                2.0
            } else {
                0.0
            };
        ui.painter().circle_filled(
            center,
            rad,
            theme::lerp_color(theme::glass(0.08 * h), theme::text(), k),
        );
        if k > 0.0 {
            ui.painter()
                .circle_filled(pos2(body.left(), center.y), 3.2 * k, a);
        }
        widgets::icon_at(
            ui,
            center,
            g,
            (size * 0.43).min(20.0),
            theme::lerp_color(theme::text(), theme::on_text(), k),
        );
        if response.clicked() {
            app.actions.push(Action::Go(page));
        }
    }
    let center = pos2(c, top + 7.5 * size);
    if app.current().is_some() {
        if round(
            ui,
            center,
            size * 0.8,
            icon::HEADPHONES,
            crate::tr!("signal-station"),
            id.with("np"),
            false,
        ) {
            app.actions.push(Action::OpenNowPlaying(true));
        }
    } else if round(
        ui,
        center,
        size * 0.8,
        icon::SEARCH,
        crate::tr!("settings-search"),
        id.with("find"),
        false,
    ) {
        app.search_refocus = true;
    }
}
const DIGITS: [[u8; 7]; 10] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [30, 1, 1, 14, 1, 1, 30],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 16, 30, 1, 1, 30],
    [14, 16, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 1, 14],
];
pub(super) fn digits(ui: &Ui, origin: Pos2, s: &str, step: f32, color: Color32) {
    let mut x = origin.x;
    for byte in s.bytes() {
        if byte == b':' {
            for y in [2.0, 4.0] {
                ui.painter()
                    .circle_filled(pos2(x, origin.y + y * step), step * 0.41, color);
            }
            x += step * 2.0;
        } else if byte.is_ascii_digit() {
            for (y, mask) in DIGITS[(byte - b'0') as usize].iter().enumerate() {
                for col in 0..5 {
                    if mask & (16 >> col) != 0 {
                        ui.painter().circle_filled(
                            pos2(x + col as f32 * step, origin.y + y as f32 * step),
                            step * 0.38,
                            color,
                        );
                    }
                }
            }
            x += step * 6.0;
        }
    }
}
fn local_time() -> (i64, i64) {
    let sec = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let minutes = sec / 60 + crate::ytmapi::utc_offset_minutes() as i64;
    (
        minutes.div_euclid(60).rem_euclid(24),
        minutes.rem_euclid(60),
    )
}
pub(super) fn mast(ui: &mut Ui, accent: Color32) {
    let w = ui.available_width();
    let px = (w * 0.061).clamp(26.0, 82.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, px * 1.42 + 34.0), Sense::hover());
    if !ui.is_rect_visible(r) {
        return;
    }
    let (hh, mm) = local_time();
    let greeting = match hh {
        5..=11 => crate::tr!("signal-am"),
        12..=16 => crate::tr!("signal-pm"),
        _ => crate::tr!("signal-eve"),
    };
    let p = ui.painter();
    p.circle_filled(r.min + vec2(4.0, 15.0), 3.6, accent);
    p.text(
        r.min + vec2(18.0, 15.0),
        Align2::LEFT_CENTER,
        greeting,
        FontId::monospace(12.0),
        theme::text_dim(),
    );
    let title = crate::tr!("signal-frequency");
    widgets::text_at(
        ui,
        r.min + vec2(-2.0, 23.0),
        title,
        theme::bold(px),
        theme::text(),
        w * 0.74,
    );
    if w > 480.0 {
        let step = (w / 245.0).clamp(3.4, 6.2);
        let x = r.right() - step * 25.0;
        digits(
            ui,
            pos2(x, r.center().y - 3.0 * step),
            &format!("{hh:02}:{mm:02}"),
            step,
            theme::text(),
        );
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(15));
    }
}
pub(super) fn tuner(app: &mut App, ui: &mut Ui) {
    let accent = app.accent_color();
    let Some(home) = &app.home else { return };
    if home.chips.is_empty() {
        return;
    }
    let w = ui.available_width();
    let count = home.chips.len() + 1;
    let id = ui.scope_id().with("tuner");
    let active = home
        .chips
        .iter()
        .position(|c| c.selected)
        .map_or(0, |i| i + 1);
    let selected = ui.ctx().animate_value_with_time(
        id,
        active as f32,
        if theme::anim_off() {
            0.0
        } else {
            0.22 * theme::speed()
        },
    );
    egui::ScrollArea::horizontal()
        .id_salt(id)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            let step = (w / count as f32).max(86.0);
            let (r, _) = ui.allocate_exact_size(vec2(step * count as f32, 56.0), Sense::hover());
            let p = ui.painter();
            p.hline(
                r.x_range(),
                r.top() + 17.0,
                Stroke::new(1.0, theme::glass(0.24)),
            );
            for i in 0..count {
                let x = r.left() + (i as f32 + 0.5) * step;
                let rr = Rect::from_min_size(pos2(x - step / 2.0, r.top()), vec2(step, 50.0));
                let chip = i.checked_sub(1).map(|k| &home.chips[k]);
                let name = chip.map_or(crate::tr!("signal-all"), |v| {
                    super::pages::browse_label(&v.title)
                });
                let b = hit(ui, rr, id.with(i), name).on_hover_text(name);
                for j in -4..4 {
                    let at = x + j as f32 * step / 8.0;
                    p.vline(
                        at,
                        r.top() + if j == 0 { 3.0 } else { 11.0 }..=r.top() + 17.0,
                        Stroke::new(1.0, theme::glass(if j == 0 { 0.7 } else { 0.3 })),
                    );
                }
                let color = if i == active || b.hovered() {
                    theme::text()
                } else {
                    theme::text_dim()
                };
                let g = widgets::galley(ui, name, theme::semibold(12.5), color, step - 5.0);
                p.galley(pos2(x - g.size().x * 0.5, r.top() + 24.0), g, color);
                if b.clicked() {
                    app.actions.push(Action::HomeChip(
                        chip.filter(|c| !c.selected).and_then(|c| c.params.clone()),
                    ));
                }
            }
            let x = r.left() + (selected + 0.5) * step;
            p.rect_filled(
                Rect::from_center_size(pos2(x, r.top() + 10.0), vec2(4.0, 20.0)),
                1.0,
                accent,
            );
        });
}

pub(super) fn vinyl(ui: &Ui, c: Pos2, r: f32, accent: Color32, angle: f32) {
    let p = ui.painter();
    p.circle_filled(c, r, Color32::from_gray(21));
    for i in 0..44 {
        let rad = r * (0.39 + i as f32 * 0.014);
        p.circle_stroke(
            c,
            rad,
            Stroke::new(
                if i % 9 == 0 { 1.4 } else { 0.7 },
                Color32::from_gray(if i % 9 == 0 { 72 } else { 46 }),
            ),
        );
    }
    for turn in [0.0, std::f32::consts::PI] {
        for j in -16_i32..=16 {
            let dir = Vec2::angled(turn + angle + j as f32 * 0.012);
            p.line_segment(
                [c + dir * r * 0.4, c + dir * r * 0.975],
                Stroke::new(1.4, Color32::from_white_alpha((17 - j.abs() as u8) * 2)),
            );
        }
    }
    p.circle_filled(c, r * 0.36, accent);
    p.circle_filled(c, r * 0.052, Color32::BLACK);
    p.circle_stroke(c, r, Stroke::new(1.0, Color32::from_gray(84)));
}
pub(super) fn idle(app: &mut App, ui: &Ui, r: Rect) {
    let a = app.accent_color();
    let c = r.center();
    let id = ui.scope_id().with("idle-deck");
    let label = crate::tr!("signal-idle");
    let x = r.left() + 44.0;
    vinyl(ui, pos2(x, c.y), 23.0, a, -0.72);
    if r.width() > 360.0 {
        widgets::text_at(
            ui,
            pos2(x + 36.0, c.y - 20.0),
            label,
            theme::semibold(16.0),
            theme::text(),
            r.width() * 0.45,
        );
        widgets::text_at(
            ui,
            pos2(x + 36.0, c.y + 3.0),
            crate::tr!("signal-idle-detail"),
            theme::regular(12.0),
            theme::text_dim(),
            r.width() * 0.45,
        );
    }
    let find = Rect::from_center_size(pos2(r.right() - 102.0, c.y), vec2(160.0, 42.0));
    let b = hit(ui, find, id, crate::tr!("settings-search"));
    ui.painter()
        .rect_filled(find, 24.0, if b.hovered() { a } else { theme::text() });
    widgets::icon_at(
        ui,
        find.left_center() + vec2(23.0, 0.0),
        icon::SEARCH,
        17.0,
        theme::on_text(),
    );
    ui.painter().text(
        find.center() + vec2(9.0, 0.0),
        Align2::CENTER_CENTER,
        crate::tr!("signal-find"),
        theme::semibold(14.0),
        theme::on_text(),
    );
    if b.clicked() {
        app.search_refocus = true;
    }
    if r.width() > 600.0 {
        let n = ((find.left() - c.x - 22.0) / 7.0) as usize;
        for j in 0..n {
            for i in -2..=2 {
                ui.painter().circle_filled(
                    pos2(c.x + j as f32 * 7.0, c.y + i as f32 * 7.0),
                    1.35,
                    theme::glass(0.2),
                );
            }
        }
    }
}

/// Extra commands remain available through the expanded transport.
pub(super) fn deck(app: &mut App, ui: &mut Ui, r: Rect, now: f64) -> bool {
    let Some(t) = app.current().cloned() else {
        return false;
    };
    if r.width() < 720.0 || app.phone_plays() || app.tempo_on || app.buffering {
        return false;
    }
    let id = ui.scope_id().with("transport-deck");
    let expanded = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if expanded {
        super::shell::player_bar(app, ui, now);
        let close = Rect::from_center_size(pos2(r.center().x, r.top() + 9.0), vec2(48.0, 16.0));
        let b = hit(ui, close, id.with("less"), crate::tr!("signal-compact"));
        ui.painter()
            .rect_filled(close.shrink2(vec2(4.0, 6.0)), 2.0, theme::glass(0.38));
        if b.clicked() {
            ui.data_mut(|d| d.insert_temp(id, false));
        }
        return true;
    }
    let a = app.accent_color();
    let mid = r.center();
    let half = (r.width() * 0.2).clamp(146.0, 230.0);
    let left = r.with_max_x(mid.x - half - 6.0);
    let center = r.with_min_x(mid.x - half).with_max_x(mid.x + half);
    let right = r.with_min_x(mid.x + half + 6.0);
    for area in [left, center, right] {
        ui.painter().rect_filled(area, 18.0, material(true));
        ui.painter().rect_stroke(
            area,
            18.0,
            Stroke::new(1.0, theme::glass(0.16)),
            egui::StrokeKind::Inside,
        );
    }
    let song = hit(ui, left.shrink(3.0), id.with("song"), &t.title).on_hover_text(&t.title);
    let art = Rect::from_center_size(left.left_center() + vec2(40.0, 0.0), Vec2::splat(56.0));
    super::cover_fade::show(ui, "deck-song", &t, |ui, t| {
        widgets::paint_song_cover_shown(
            ui,
            art,
            t,
            8.0,
            (56.0 * ui.ctx().pixels_per_point()) as u32,
        )
    });
    if song.clicked() {
        app.actions.push(Action::OpenNowPlaying(!app.np_open));
    }
    super::bar_swipe::swipe(app, ui.ctx(), left, "bar", None);
    let at = left.left_center() + vec2(82.0, -21.0);
    widgets::text_at(
        ui,
        at,
        &t.title,
        theme::bold(15.0),
        theme::text(),
        left.width() - 98.0,
    );
    widgets::text_at(
        ui,
        at + vec2(0.0, 23.0),
        &t.artist_line(),
        theme::regular(13.0),
        theme::text_dim(),
        left.width() - 98.0,
    );
    let playing = app.playing();
    if playing {
        let pulse=if theme::anim_off(){0.0}else{(now as f32*3.0).sin()*theme::motion_amount()};
        ui.painter().circle_filled(art.right_bottom()-vec2(7.0,7.0),6.0,Color32::BLACK);
        ui.painter().circle_filled(art.right_bottom()-vec2(7.0,7.0),3.5+0.8*pulse,a);
    }
    let y = mid.y - 9.0;
    let k = half.min(175.0) / 3.1;
    let shuffled = app.queue.shuffled();
    let smart = app.smart_shuffle_enabled && !app.phone_plays();
    let repeat = app.queue.repeat;
    let controls = [
        (icon::SHUFFLE, crate::tr!("ui-shuffle"), shuffled),
        (icon::SKIP_BACK, crate::tr!("ui-previous"), false),
        (
            if playing { icon::PAUSE } else { icon::PLAY },
            if playing {
                crate::tr!("ui-pause")
            } else {
                crate::tr!("ui-play")
            },
            true,
        ),
        (icon::SKIP_FORWARD, crate::tr!("ui-next"), false),
        (
            if repeat == super::Repeat::One {
                icon::REPEAT_1
            } else {
                icon::REPEAT
            },
            crate::tr!("ui-repeat"),
            repeat != super::Repeat::Off,
        ),
    ];
    for (i, (g, label, active)) in controls.into_iter().enumerate() {
        let c = pos2(mid.x + (i as f32 - 2.0) * k, y);
        if round(
            ui,
            c,
            if i == 2 { 46.0 } else { 36.0 },
            g,
            label,
            id.with(i),
            active,
        ) {
            match i {
                0 => app.actions.push(Action::SetShuffleMode(if !shuffled {
                    super::ShuffleState::On
                } else if smart && !app.smart_shuffle {
                    super::ShuffleState::Smart
                } else {
                    super::ShuffleState::Off
                })),
                1 => app.prev(),
                2 => app.actions.push(Action::TogglePlay),
                3 => app.next(),
                _ => app.queue.repeat = repeat.next(),
            }
        }
        if i == 0 && smart && shuffled && app.smart_shuffle {
            ui.painter().circle_filled(c + vec2(14.0, -14.0), 3.0, a);
        }
    }
    let times = super::nowplaying::song_times(app, &t);
    let line = Rect::from_center_size(
        pos2(mid.x, r.bottom() - 13.0),
        vec2(center.width() - 112.0, 18.0),
    );
    super::nowplaying::seek_line(app, ui, line, id.with("seek"), times, a);
    for (x, sec) in [
        (center.left() + 29.0, times.0),
        (center.right() - 29.0, times.1),
    ] {
        ui.painter().text(
            pos2(x, line.center().y),
            Align2::CENTER_CENTER,
            super::fmt_time(sec as u32),
            FontId::monospace(10.0),
            theme::text_dim(),
        );
    }
    let start = right.left() + 40.0;
    super::instrument::dial(app, ui, pos2(start, mid.y));
    let gap = ((right.width() - 80.0) / 3.0).min(62.0);
    for (i, (glyph, label)) in [
        (icon::LIST_MUSIC, crate::tr!("ui-queue")),
        (icon::HEADPHONES, crate::tr!("signal-station")),
        (icon::ELLIPSIS_VERTICAL, crate::tr!("signal-controls")),
    ]
    .into_iter()
    .enumerate()
    {
        if round(
            ui,
            pos2(right.right() - gap * (2.5 - i as f32), mid.y),
            36.0,
            glyph,
            label,
            id.with(("extra", i)),
            i == 0 && app.queue_open,
        ) {
            match i {
                0 => app.toggle_queue(),
                1 => app.actions.push(Action::OpenNowPlaying(!app.np_open)),
                _ => {
                    ui.data_mut(|d| d.insert_temp(id, true));
                }
            }
        }
    }
    true
}

pub(super) fn pattern_id() -> egui::Id {
    egui::Id::unique("glyph-pattern")
}
pub(super) fn matrix(ui: &Ui, r: Rect, style: usize, dense: bool, brightness: f32) {
    if !ui.is_rect_visible(r) {
        return;
    }
    let motion = !theme::anim_off() && theme::motion_amount() > 0.0;
    let phase = if motion {
        ui.input(|i| i.time) as f32 * theme::anim_speed() * 1.35
    } else {
        1.0
    };
    let n = if dense { 7 } else { 5 };
    let spacing = r.height() / n as f32;
    let cols = ((r.width() / spacing).floor() as i32).clamp(1, 72);
    let mid = r.center();
    for row in 0..n {
        for col in 0..cols {
            let x = col as f32 - (cols - 1) as f32 * 0.5;
            let y = row as f32 - (n - 1) as f32 * 0.5;
            let k = match style {
                0 => ((col as f32 / cols as f32 - phase * 0.42) * std::f32::consts::TAU)
                    .cos()
                    .max(0.0)
                    .powi(6),
                1 => (x.hypot(y) - phase * 3.0).cos() * 0.5 + 0.5,
                _ => {
                    1.0 - ((y - (x * 0.52 + phase * 3.0).sin() * n as f32 * 0.34).abs() * 0.55)
                        .min(1.0)
                }
            };
            ui.painter().circle_filled(
                mid + vec2(x, y) * spacing,
                spacing * 0.32,
                theme::glass((0.12 + k * 0.8) * brightness),
            );
        }
    }
    if motion {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(50));
    }
}

#[cfg(debug_assertions)]
pub(super) fn showcase(app: &mut App, ui: &mut Ui) {
    ui.heading(crate::BRAND);
    mast(ui, app.accent_color());
    ui.horizontal(|ui| {
        for i in 0..3 {
            let (r, _) = ui.allocate_exact_size(vec2(140.0, 44.0), Sense::hover());
            matrix(ui, r, i, app.dense_matrix, app.matrix_power);
        }
    });
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 104.0), Sense::hover());
    idle(app, ui, r);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
    super::instrument::dial(app, ui, r.center());
    vinyl(
        ui,
        r.left_center() + vec2(50.0, 0.0),
        45.0,
        app.accent_color(),
        0.4,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glyphs_render_in_both_palettes_at_compact_and_full_sizes() {
        for light in [true, false] {
            let ctx = egui::Context::default();
            ctx.set_visuals(if light {
                egui::Visuals::light()
            } else {
                egui::Visuals::dark()
            });
            let mut out = ctx.run_ui(Default::default(), |ui| {
                for i in 0..3 {
                    let (r, _) = ui.allocate_exact_size(vec2(180.0, 42.0), Sense::hover());
                    matrix(ui, r, i, i == 2, 1.0);
                }
                digits(ui, pos2(40.0, 175.0), "01:23", 4.0, Color32::WHITE);
                vinyl(ui, pos2(220.0, 190.0), 40.0, Color32::RED, 0.0);
            });
            out.textures_delta.clear();
            assert!(out.shapes.len() > 100);
        }
    }
}
