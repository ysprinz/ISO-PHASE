//! Spatial primitives shared by the workspace, archive and player.
mod chroma;
pub(super) mod horizon;
pub(super) mod marks;
pub(super) mod motion;
pub(super) mod profile;
use super::{Action, App, LibTab, Page, widgets};
use crate::theme::{self, icon};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

/// Feather the bottom of the page without a full-window blur pass.
pub(super) fn chroma_fade(ui: &Ui, page: Rect, height: f32) {
    let mut mesh = egui::Mesh::default();
    let h = (height * 1.55).min(page.height());
    for i in 0..=8 {
        let t = i as f32 / 8.;
        let y = page.bottom() - h * (1. - t);
        let tint = theme::with_alpha(theme::bg(), 0.93 * t * t * (3. - 2. * t));
        mesh.colored_vertex(pos2(ui.clip_rect().left(), y), tint);
        mesh.colored_vertex(pos2(page.right(), y), tint);
        if i > 0 {
            let j = i * 2;
            mesh.add_triangle(j - 2, j - 1, j);
            mesh.add_triangle(j, j - 1, j + 1);
        }
    }
    ui.painter().add(mesh);
}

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
    let h = theme::anim_bool(ui.ctx(), id.with("hot"), b.hovered(), motion::HOVER);
    let p = theme::anim_bool(
        ui.ctx(),
        id.with("down"),
        b.is_pointer_button_down_on(),
        motion::PRESS,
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
    let middle = ui.ctx().content_rect().center().y;
    let size = size.min(((middle - r.top() - 48.).min(r.bottom() - middle - 8.) / 4.).max(25.));
    let top = middle - size * 4.;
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
        let k = theme::anim_bool(ui.ctx(), response.id.with("sel"), active, motion::TOGGLE)
            .clamp(0.0, 1.0);
        let h = theme::anim_bool(
            ui.ctx(),
            response.id.with("h"),
            response.hovered(),
            motion::HOVER,
        );
        let press = theme::anim_bool(
            ui.ctx(),
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            motion::PRESS,
        );
        let rad = size * 0.4 - 2. * press * theme::motion_amount();
        ui.painter().circle_filled(
            center,
            rad,
            theme::lerp_color(theme::glass(0.08 * h), theme::text(), k),
        );
        if active {
            let y = motion::spring(ui.ctx(), id.with("nav"), i as f32, motion::FLUID);
            ui.painter()
                .circle_filled(pos2(body.left(), top + size * (y + 0.5)), 3., a);
        }
        let ink = theme::lerp_color(theme::text(), theme::on_text(), k);
        let px = (size * 0.43).min(20.);
        match i {
            0 => marks::draw(ui, center, px, marks::Mark::Frequency, ink),
            5 => marks::draw(ui, center, px, marks::Mark::Activity, ink),
            _ => widgets::icon_at(ui, center, g, px, ink),
        }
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
    let px = (w * 0.065).clamp(28.0, 48.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, px * 1.42 + 41.0), Sense::hover());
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
    p.rect_filled(
        Rect::from_min_size(r.min + vec2(1., 12.), Vec2::splat(6.)),
        0.,
        accent,
    );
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
        p.text(
            r.right_center() + vec2(0., 8.),
            Align2::RIGHT_CENTER,
            format!("{hh:02}:{mm:02}"),
            theme::signature((w * 0.041).clamp(24., 42.)),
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
    let id = egui::Id::unique("discover-tuner");
    let active = home
        .chips
        .iter()
        .position(|c| c.selected)
        .map_or(0, |i| i + 1);
    let selected = motion::spring(
        ui.ctx(),
        id.with("station"),
        active as f32,
        motion::PRECISION,
    );
    egui::ScrollArea::horizontal()
        .id_salt(id)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            let step = (w / count as f32).max(86.0);
            let (r, _) = ui.allocate_exact_size(vec2(step * count as f32, 56.0), Sense::hover());
            let p = ui.painter();
            let mut preview = None;
            let mut tune = None;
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
                let b = widgets::named(ui.interact(rr, id.with(i), Sense::click_and_drag()), name)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                widgets::focus_ring(ui, &b, rr, 3.);
                if b.dragged() || b.drag_stopped() {
                    let target = ui.input(|input| input.pointer.latest_pos()).map_or(i, |p| {
                        (((p.x - r.left()) / step).floor() as usize).min(count - 1)
                    });
                    preview = Some(target);
                    if b.drag_stopped() {
                        tune = Some(target);
                    }
                }
                if b.has_focus() {
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            b.id,
                            egui::EventFilter {
                                horizontal_arrows: true,
                                ..Default::default()
                            },
                        )
                    });
                    let next = ui.input_mut(|input| {
                        let mut key = |k| input.consume_key(egui::Modifiers::NONE, k);
                        if key(egui::Key::ArrowRight) {
                            Some((i + 1).min(count - 1))
                        } else if key(egui::Key::ArrowLeft) {
                            Some(i.saturating_sub(1))
                        } else if key(egui::Key::Home) {
                            Some(0)
                        } else if key(egui::Key::End) {
                            Some(count - 1)
                        } else {
                            None
                        }
                    });
                    if tune.is_none() {
                        tune = next;
                    }
                }
                for j in -4..4 {
                    let at = x + j as f32 * step / 8.0;
                    p.vline(
                        at,
                        r.top() + if j == 0 { 3.0 } else { 11.0 }..=r.top() + 17.0,
                        Stroke::new(1.0, theme::glass(if j == 0 { 0.7 } else { 0.3 })),
                    );
                }
                let emphasis = (1. - (selected - i as f32).abs()).clamp(0., 1.);
                let color = if b.hovered() {
                    theme::text()
                } else {
                    theme::lerp_color(theme::text_dim(), theme::text(), emphasis)
                };
                let g = widgets::galley(ui, name, theme::semibold(12.5), color, step - 5.0);
                p.galley(pos2(x - g.size().x * 0.5, r.top() + 24.0), g, color);
                if b.clicked() {
                    tune = Some(i);
                }
            }
            if let Some(i) = tune {
                ui.memory_mut(|m| m.request_focus(id.with(i)));
                ui.scroll_to_rect(
                    Rect::from_min_size(r.min + vec2(step * i as f32, 0.), vec2(step, r.height())),
                    None,
                );
                if i != active {
                    app.actions.push(Action::HomeChip(
                        i.checked_sub(1).and_then(|k| home.chips[k].params.clone()),
                    ));
                }
            }
            let x = r.left() + (preview.map_or(selected, |i| i as f32) + 0.5) * step;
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
                Stroke::new(
                    1.4,
                    Color32::from_white_alpha((17 - j.unsigned_abs() as u8) * 2),
                ),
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
    motion::phase_mark(
        ui.painter(),
        pos2(r.left() + 17., c.y - 10.),
        20.,
        0.,
        theme::text(),
    );
    let find = Rect::from_center_size(pos2(r.right() - 70., c.y), vec2(120., 34.));
    widgets::text_at(
        ui,
        pos2(r.left() + 50., c.y - 9.),
        label,
        theme::semibold(14.),
        theme::text(),
        (find.left() - r.left() - 54.).max(1.),
    );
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
}

/// The transport morph uses two touching trapezoids at rest and two bars while playing.
fn play_face(ui: &Ui, c: Pos2, r: f32, t: f32) {
    let ink = Color32::from_gray(22);
    let p = ui.painter();
    let point = |x: f32, y: f32| c + vec2(x, y) * r;
    for (l, r, h, k) in [
        (
            -0.29 - 0.04 * t,
            0.12 - 0.23 * t,
            0.42 - 0.04 * t,
            0.21 + 0.17 * t,
        ),
        (0.12 - 0.01 * t, 0.53 - 0.2 * t, 0.21 + 0.17 * t, 0.38 * t),
    ] {
        p.add(egui::Shape::convex_polygon(
            vec![point(l, -h), point(r, -k), point(r, k), point(l, h)],
            ink,
            Stroke::NONE,
        ));
    }
}
fn secondary(
    ui: &Ui,
    c: Pos2,
    id: egui::Id,
    g: char,
    label: &str,
    active: bool,
    accent: Color32,
) -> egui::Response {
    let b = hit(ui, Rect::from_center_size(c, Vec2::splat(30.)), id, label).on_hover_text(label);
    let h = theme::anim_bool(ui.ctx(), id.with("hover"), b.hovered(), motion::HOVER);
    let press = theme::anim_bool(
        ui.ctx(),
        id.with("press"),
        b.is_pointer_button_down_on(),
        motion::PRESS,
    );
    let k = theme::anim_bool(ui.ctx(), id.with("active"), active, motion::ICON);
    let ink = theme::lerp_color(
        theme::lerp_color(theme::text_dim(), theme::text(), h),
        accent,
        k,
    );
    ui.painter().circle_filled(c, 14., theme::glass(h * 0.065));
    let size = 16. + (h - 2. * press) * theme::motion_amount();
    let direction = match g {
        icon::SKIP_BACK => -1.,
        icon::SKIP_FORWARD => 1.,
        _ => 0.,
    };
    let c = c + vec2(direction * 2. * press * theme::motion_amount(), 0.);
    if g == icon::MONITOR_SPEAKER {
        marks::draw(ui, c, size, marks::Mark::Output, ink);
    } else {
        widgets::icon_at(ui, c, g, size, ink);
    }
    b
}
fn shuffle(app: &mut App) {
    app.actions
        .push(Action::SetShuffleMode(if !app.queue.shuffled() {
            super::ShuffleState::On
        } else if app.smart_shuffle_enabled && !app.smart_shuffle {
            super::ShuffleState::Smart
        } else {
            super::ShuffleState::Off
        }));
}
fn song_title(ui: &Ui, rect: Rect, title: &str, hovered: bool, id: egui::Id) {
    let font = theme::semibold(14.);
    let ink = chroma::IVORY;
    if !hovered || theme::anim_off() || theme::motion_amount() == 0. {
        ui.data_mut(|d| d.remove::<f64>(id));
        widgets::text_at(ui, rect.min, title, font, ink, rect.width());
        return;
    }
    let g = ui.painter().layout_no_wrap(title.to_owned(), font, ink);
    let extra = (g.size().x - rect.width()).max(0.);
    let now = ui.input(|i| i.time);
    let start = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || now));
    let x = (((now - start) as f32 - 0.85) * 35.).clamp(0., extra);
    if x < extra {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(if now - start < 0.8 {
                90
            } else {
                16
            }));
    }
    ui.painter()
        .with_clip_rect(rect)
        .galley(rect.min - vec2(x, 0.), g, ink);
}

pub(super) fn deck(app: &mut App, ui: &mut Ui, r: Rect, now: f64) -> bool {
    let Some(t) = app.current().cloned() else {
        return false;
    };
    if r.width() < 405. || app.phone_plays() || app.tempo_on {
        return false;
    }
    let id = ui.scope_id().with("transport-deck");
    if app.horizon.extended {
        super::shell::player_bar(app, ui, now);
        let close = Rect::from_center_size(pos2(r.center().x, r.top() + 7.), vec2(48., 14.));
        let b = hit(ui, close, id.with("less"), crate::tr!("signal-compact"))
            .on_hover_text(crate::tr!("signal-compact"));
        ui.painter()
            .rect_filled(close.shrink2(vec2(4., 5.)), 2., theme::glass(0.44));
        if b.clicked() {
            app.horizon.extended = false;
        }
        return true;
    }
    let slot = r;
    let compact = slot.width() < 810.;
    let narrow = slot.width() < 620.;
    let (r, open) = app
        .horizon
        .surface(ui, slot, now, app.queue_shown(), app.seek_drag.is_some());
    let reveal = ((open - 0.53) / 0.47).clamp(0., 1.);
    let reveal = reveal * reveal * (3. - 2. * reveal);
    app.full_rate_frame |= open > 0. && open < 1.;
    let mut chroma = std::mem::take(&mut app.horizon.chroma);
    let palette = chroma.palette(&t.id, app.cover_colours(), now, ui);
    app.horizon.chroma = chroma;
    chroma::paint(ui, r, open, palette);
    // The library scrolls underneath. Block its clicks and hover tips without
    // adding a keyboard stop. The controls registered below take priority.
    ui.interact(r, id.with("surface"), Sense::CLICK);
    let a = app.accent_color();
    let mid = r.center() - vec2(0., 10. * open);
    let gap = if narrow {
        32.
    } else {
        (slot.width() * 0.048).clamp(36., 48.)
    };
    let transport = mid.x + if narrow { slot.width() * 0.08 } else { 0. };
    let heart = !narrow && reveal > 0.;
    let expanded_end = transport - gap * (if compact { 1. } else { 2. }) - 26.;
    let primary_x = egui::lerp((r.right() - chroma::OFFSET)..=transport, open);
    let song_area = Rect::from_min_max(
        r.min + vec2(4., 2.),
        pos2(
            egui::lerp(
                (primary_x - 28.)..=(expanded_end - if narrow { 0. } else { 37. }),
                open,
            ),
            mid.y + 23.,
        ),
    );
    let song = hit(
        ui,
        song_area,
        id.with("song"),
        if open < 0.95 {
            crate::tr!("horizon-expand")
        } else {
            &t.title
        },
    );
    let side = 44.;
    let art = Rect::from_center_size(
        pos2(r.left() + 8. + 4. * open + side / 2., mid.y),
        Vec2::splat(side),
    );
    let stamp = ui.ctx().cumulative_frame_nr();
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("dock-art"), (stamp, art)));
    super::cover_fade::show(ui, "deck-song", &t, |ui, t| {
        widgets::paint_song_cover_shown(
            ui,
            art,
            t,
            22. - 17. * open,
            (44. * ui.ctx().pixels_per_point()) as u32,
        )
    });
    if song.clicked() {
        if open < 0.95 {
            app.horizon.expand();
            ui.ctx().request_repaint();
        } else {
            app.actions.push(Action::OpenNowPlaying(!app.np_open));
        }
    }
    super::bar_swipe::swipe(app, ui.ctx(), song_area, "bar", None);
    let at = pos2(art.right() + 11., mid.y - 18.);
    let width = (song_area.right() - at.x - 6.).max(1.);
    let change = motion::replacement(ui.ctx(), id.with("identity"), egui::Id::unique(&t.id));
    let at = at + vec2(0., 3. * (1. - change) * theme::motion_amount());
    let opacity = ui.opacity();
    ui.multiply_opacity(0.32 + 0.68 * change);
    song_title(
        ui,
        Rect::from_min_size(at, vec2(width, 20.)),
        &t.title,
        song.hovered(),
        id.with(("title", &t.id)),
    );
    widgets::text_at(
        ui,
        at + vec2(0., 20.),
        &t.artist_line(),
        theme::regular(12.),
        Color32::from_gray(215),
        width,
    );
    ui.set_opacity(opacity);
    let liked = app.heard_liked();
    if heart {
        ui.set_opacity(opacity * reveal);
        let c = pos2(expanded_end - 18., mid.y);
        let label = if liked {
            crate::tr!("ui-unlike")
        } else {
            crate::tr!("ui-like-song")
        };
        let b = hit(
            ui,
            Rect::from_center_size(c, Vec2::splat(32.)),
            id.with("fav"),
            label,
        )
        .on_hover_text(label);
        let fill = motion::spring(
            ui.ctx(),
            b.id.with("fill"),
            f32::from(liked),
            motion::PRECISION,
        );
        widgets::heart(
            ui,
            c,
            16. + 4. * fill * (1. - fill),
            fill,
            if b.hovered() {
                theme::text()
            } else {
                theme::text_dim()
            },
            a,
        );
        if b.clicked()
            && let Some(act) = app.heard_like_action(!liked)
        {
            app.actions.push(act);
        }
    }
    let y = mid.y;
    let playing = app.playing();
    let repeat = app.queue.repeat;
    for (i, (g, label, on)) in [
        (
            icon::SHUFFLE,
            crate::tr!("ui-shuffle"),
            app.queue.shuffled(),
        ),
        (icon::SKIP_BACK, crate::tr!("ui-previous"), false),
        (
            icon::PLAY,
            if playing {
                crate::tr!("ui-pause")
            } else {
                crate::tr!("ui-play")
            },
            playing,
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
    ]
    .into_iter()
    .enumerate()
    {
        if compact && (i == 0 || i == 4) {
            continue;
        }
        let main = i == 2;
        if !main && reveal == 0. {
            continue;
        }
        ui.set_opacity(if main { opacity } else { opacity * reveal });
        let c = pos2(
            match i {
                2 => primary_x,
                3 => egui::lerp((r.right() - 26.)..=(transport + gap), open),
                _ => transport + (i as f32 - 2.) * gap,
            },
            y,
        );
        let b = if i == 2 {
            let radius = egui::lerp(15.5..=if narrow { 16. } else { 19. }, open);
            if open < 0.68 {
                chroma::orbit(app, ui, c, &t, palette[2], 1. - (open / 0.68).clamp(0., 1.));
            }
            let b = hit(
                ui,
                Rect::from_center_size(c, Vec2::splat(radius * 2.)),
                id.with(i),
                label,
            )
            .on_hover_text(label);
            let down = theme::anim_bool(
                ui.ctx(),
                id.with("down"),
                b.is_pointer_button_down_on(),
                0.1,
            );
            let radius = radius - 1.6 * down * theme::motion_amount();
            ui.painter().circle_filled(c, radius, chroma::IVORY);
            if !app.buffering {
                play_face(
                    ui,
                    c,
                    radius,
                    motion::spring(
                        ui.ctx(),
                        id.with("playing"),
                        f32::from(playing),
                        motion::PRECISION,
                    )
                    .clamp(0., 1.),
                );
            } else {
                for i in 0..3 {
                    let phase = if theme::anim_off() {
                        1.
                    } else {
                        0.62 + 0.36 * (now as f32 * 8. - i as f32 * 1.5).sin()
                    };
                    ui.painter().circle_filled(
                        c + vec2((i as f32 - 1.) * 5., 0.),
                        1.8,
                        theme::with_alpha(Color32::BLACK, phase),
                    );
                }
                if !theme::anim_off() {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(50));
                }
            }
            b
        } else {
            secondary(ui, c, id.with(i), g, label, on, a)
        };
        if b.clicked()
            && (i != 2
                || b.interact_pointer_pos()
                    .is_none_or(|p| p.distance(c) <= 16. + 4. * open))
        {
            match i {
                0 => shuffle(app),
                1 => app.prev(),
                2 => app.actions.push(Action::TogglePlay),
                3 => app.next(),
                _ => app.queue.repeat = repeat.next(),
            }
        }
        if i == 0 && on && app.smart_shuffle {
            ui.painter().circle_filled(c + vec2(10., -9.), 2., a);
        }
    }
    ui.set_opacity(opacity);
    let times = super::nowplaying::song_times(app, &t);
    if reveal <= 0. {
        return true;
    }
    let inset = if times.1 >= 3600. { 73. } else { 58. };
    let line = Rect::from_center_size(
        pos2(r.center().x, r.bottom() - 15.),
        vec2((r.width() - 2. * inset).max(10.), 20.),
    );
    super::nowplaying::precision_line(app, ui, line, id.with("seek"), times, a, reveal);
    ui.set_opacity(opacity * reveal);
    for (x, sec) in [
        (r.left() + inset * 0.5, times.0),
        (r.right() - inset * 0.5, times.1),
    ] {
        ui.painter().text(
            pos2(x, line.center().y),
            Align2::CENTER_CENTER,
            super::fmt_time(sec as u32),
            FontId::monospace(11.),
            theme::text_dim(),
        );
    }
    let gap = if compact {
        33.
    } else {
        (slot.width() * 0.038).clamp(34., 44.)
    };
    let end = pos2(r.right() - 25., mid.y);
    if !narrow {
        super::instrument::volume_dial(
            app,
            ui,
            end - vec2(gap * if compact { 2.4 } else { 5.35 }, 0.),
            21.,
        );
    }
    if !compact && app.horizon.mode != horizon::Mode::Expanded {
        let pinned = app.horizon.pinned;
        if secondary(
            ui,
            end - vec2(4. * gap, 0.),
            id.with("pin"),
            if pinned { icon::PIN_OFF } else { icon::PIN },
            if pinned {
                crate::tr!("horizon-unpin")
            } else {
                crate::tr!("horizon-pin")
            },
            pinned,
            a,
        )
        .clicked()
        {
            app.horizon.pinned = !pinned;
        }
    }
    if !narrow {
        let output = secondary(
            ui,
            end - vec2(gap, 0.),
            id.with("device"),
            icon::MONITOR_SPEAKER,
            crate::tr!("settings-output-device"),
            app.destination.kind().is_some(),
            a,
        );
        super::pages::play_on_menu(
            app,
            output.clicked(),
            widgets::menu_popup(&output).align(egui::RectAlign::TOP_END),
            320.,
        );
    }
    if !compact {
        if secondary(
            ui,
            end - vec2(3. * gap, 0.),
            id.with("queue"),
            icon::LIST_MUSIC,
            crate::tr!("ui-queue"),
            app.queue_shown(),
            a,
        )
        .clicked()
        {
            app.toggle_queue();
        }
        if secondary(
            ui,
            end - vec2(2. * gap, 0.),
            id.with("lyrics"),
            icon::MIC_VOCAL,
            crate::tr!("signal-studio"),
            app.np_open && app.np_tab == super::NpTab::Lyrics,
            a,
        )
        .clicked()
        {
            app.toggle_lyrics();
        }
    }
    let more = secondary(
        ui,
        end,
        id.with("more"),
        icon::ELLIPSIS_VERTICAL,
        crate::tr!("signal-controls"),
        false,
        a,
    );
    widgets::menu_popup(&more)
        .align(egui::RectAlign::TOP_END)
        .show(|ui| {
            widgets::menu_body(ui, 210.);
            if compact {
                if widgets::menu_choice(ui, crate::tr!("ui-shuffle"), app.queue.shuffled()) {
                    shuffle(app);
                }
                if widgets::menu_action(
                    ui,
                    Some(if repeat == super::Repeat::One {
                        icon::REPEAT_1
                    } else {
                        icon::REPEAT
                    }),
                    crate::tr!("ui-repeat"),
                ) {
                    app.queue.repeat = repeat.next();
                }
                if widgets::menu_action(ui, Some(icon::LIST_MUSIC), crate::tr!("ui-queue")) {
                    app.toggle_queue();
                }
                if widgets::menu_action(ui, Some(icon::MIC_VOCAL), crate::tr!("signal-studio")) {
                    app.toggle_lyrics();
                }
            }
            ui.horizontal(|ui| {
                let (box_r, _) = ui.allocate_exact_size(Vec2::splat(19.), Sense::hover());
                marks::draw(
                    ui,
                    box_r.center(),
                    17.,
                    marks::Mark::Dial,
                    theme::text_dim(),
                );
                let mut v = app.audio.volume();
                if ui
                    .add(
                        egui::Slider::new(&mut v, 0.0..=1.0)
                            .text(crate::tr!("ui-volume"))
                            .show_value(false),
                    )
                    .changed()
                {
                    app.audio.set_volume(v);
                }
            });
            if app.horizon.mode != horizon::Mode::Expanded
                && widgets::menu_choice(ui, crate::tr!("horizon-pin"), app.horizon.pinned)
            {
                app.horizon.pinned = !app.horizon.pinned;
            }
            if narrow
                && widgets::menu_choice(ui, crate::tr!("ui-like-song"), liked)
                && let Some(act) = app.heard_like_action(!liked)
            {
                app.actions.push(act);
            }
            if widgets::menu_action(ui, Some(icon::HEADPHONES), crate::tr!("signal-advanced")) {
                app.horizon.extended = true;
            }
            widgets::menu_divider(ui);
            widgets::song_menu(ui, &t, None, liked, None, None, &mut app.actions);
        });
    ui.set_opacity(opacity);
    true
}

pub(super) fn pattern_id() -> egui::Id {
    egui::Id::unique("glyph-pattern")
}
pub(super) fn matrix(ui: &Ui, r: Rect, style: usize, dense: bool, brightness: f32) {
    if !ui.is_rect_visible(r) {
        return;
    }
    let motion = profile::decorative();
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
