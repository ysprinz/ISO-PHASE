//! Studio's single scroll surface. Layout stays local to the visible rows and a
//! short overscan band. The audio clock never drives a separate animation loop.
use super::{Action, App, console, nowplaying, widgets};
use crate::{
    lyrics::{Line, Lyrics, Sync},
    model::Track,
    theme::{self, icon},
};
use egui::{Align2, Color32, FontId, Rect, Ui, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    size: f32,
    center: bool,
    follow: bool,
    intensity: f32,
    offset: i32,
    big_art: bool,
    pub eco: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            size: 29.,
            center: false,
            follow: true,
            intensity: 1.,
            offset: 0,
            big_art: false,
            eco: false,
        }
    }
}
#[derive(Default)]
pub(super) struct Studio {
    pub prefs: Preferences,
    pub compact: bool,
    view: View,
}
impl Studio {
    pub fn load(raw: Option<String>) -> Self {
        Self {
            prefs: raw
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default(),
            ..Default::default()
        }
    }
    pub fn save(&self) -> String {
        serde_json::to_string(&self.prefs).unwrap_or_default()
    }
    pub fn reset(&mut self) {
        self.view = View::default();
    }
    pub fn seek(&mut self) {
        self.view.snap = true;
    }
}
#[derive(Default)]
struct View {
    key: Option<egui::Id>,
    rows: HashMap<usize, Row>,
    measured: Option<(usize, usize)>,
    tops: Vec<f32>,
    active: Option<usize>,
    previous: Option<usize>,
    changed: f64,
    manual: bool,
    snap: bool,
    y: f32,
    slide: Option<Slide>,
    last_ms: Option<i64>,
}
struct Row {
    small: Arc<egui::Galley>,
    large: Arc<egui::Galley>,
    extra: Option<Arc<egui::Galley>>,
}
struct Slide {
    start: f64,
    from: f32,
    to: f32,
}
impl Slide {
    fn sample(&self, now: f64, duration: f32) -> (f32, bool) {
        let t = if duration > 0. {
            ((now - self.start) as f32 / duration).clamp(0., 1.)
        } else {
            1.
        };
        (
            self.from + (self.to - self.from) * t * t * (3. - 2. * t),
            t < 1.,
        )
    }
}
fn current(lines: &[Line], ms: i64, last: Option<usize>) -> Option<usize> {
    if let Some(i) = last
        && lines.get(i).is_some_and(|l| i64::from(l.start) <= ms)
        && lines.get(i + 1).is_none_or(|l| i64::from(l.start) > ms)
    {
        return last;
    }
    lines
        .partition_point(|l| i64::from(l.start) <= ms)
        .checked_sub(1)
}
fn narrow(r: Rect) -> bool {
    r.width() < 760. || r.height() < 310.
}
fn config(app: &mut App, ui: &mut Ui, r: Rect) {
    let c = r.right_center() - vec2(16., 0.);
    let b = console::hit(
        ui,
        Rect::from_center_size(c, Vec2::splat(32.)),
        ui.scope_id().with("studio-settings"),
        "Studio settings",
    )
    .on_hover_text("Studio settings");
    widgets::icon_at(
        ui,
        c,
        icon::SETTINGS,
        17.,
        if b.hovered() {
            theme::text()
        } else {
            theme::text_dim()
        },
    );
    widgets::menu_popup(&b)
        .align(egui::RectAlign::BOTTOM_END)
        .show(|ui| {
            widgets::menu_body(ui, 246.);
            let s = &mut app.studio;
            let p = &mut s.prefs;
            ui.label(egui::RichText::new("Studio").font(theme::semibold(17.)));
            ui.add(
                egui::Slider::new(&mut p.size, 22.0..=36.)
                    .text("Text")
                    .suffix(" px")
                    .integer(),
            );
            ui.add(
                egui::Slider::new(&mut p.offset, -3000..=3000)
                    .step_by(50.)
                    .text("Delay")
                    .suffix(" ms"),
            );
            ui.checkbox(&mut p.center, "Center lyrics");
            if ui.checkbox(&mut p.follow, "Follow playback").changed() {
                s.view.manual = false;
                s.view.snap = true;
            }
            ui.add_enabled(
                !s.compact,
                egui::Checkbox::new(&mut p.big_art, "Favor artwork"),
            );
            ui.checkbox(&mut p.eco, "Performance mode");
            ui.add_enabled_ui(!p.eco, |ui| {
                ui.checkbox(&mut app.visualizer, "Audio spectrum");
                ui.add(egui::Slider::new(&mut p.intensity, 0.0..=1.).text("Motion"));
            });
            if ui.button("Reset Studio settings").clicked() {
                *s = Studio::default();
            }
        });
}
pub(super) fn show(app: &mut App, ui: &mut Ui, r: Rect, track: &Track, now: f64) {
    if r.height() < 60. || r.width() < 100. {
        return;
    }
    let r = if app.queue_open && app.queue_beside() {
        let q = r.with_min_x(r.right() - (r.width() * 0.26).clamp(240., 340.));
        let mut aside = ui.new_child(egui::UiBuilder::new().max_rect(q));
        aside.set_clip_rect(ui.clip_rect().intersect(q));
        super::shell::queue_list(app, &mut aside, "studio-queue");
        r.with_max_x(q.left() - 24.)
    } else {
        r
    };
    let small = narrow(r);
    app.studio.compact = small;
    let mut column = r;
    if !small {
        let gap = (r.width() * 0.062).clamp(32., 86.);
        let side = (r.width()
            * if app.studio.prefs.big_art {
                0.48
            } else {
                0.385
            })
        .min(r.height() - if app.spectrum_running { 122. } else { 92. });
        let width = (r.width() * 0.39).max(side);
        let left = if app.mirror_player {
            r.right() - width
        } else {
            r.left()
        };
        let art = Rect::from_center_size(
            pos2(
                left + width / 2.,
                r.center().y - if app.spectrum_running { 51. } else { 37. },
            ),
            Vec2::splat(side),
        );
        column = if app.mirror_player {
            r.with_max_x(left - gap)
        } else {
            r.with_min_x(left + width + gap)
        };
        let sleeve = if app.studio.prefs.eco {
            art
        } else {
            super::instrument::shared_sleeve(ui, art, super::instrument::Sleeve::Studio)
        };
        let draw = |ui: &mut Ui, t: &Track| {
            widgets::paint_song_cover_shown(
                ui,
                sleeve,
                t,
                4.,
                (side * ui.ctx().pixels_per_point()) as u32,
            )
        };
        if app.studio.prefs.eco || theme::anim_off() {
            draw(ui, track);
        } else {
            super::cover_fade::show(ui, "studio-sleeve", track, draw);
        }
        if !app.np_open {
            return;
        }
        let at = art.left_bottom() + vec2(0., 14.);
        widgets::text_at(
            ui,
            at,
            &track.title,
            theme::semibold(22.),
            theme::text(),
            side,
        );
        widgets::text_at(
            ui,
            at + vec2(0., 30.),
            &track.artist_line(),
            theme::regular(15.),
            theme::text_dim(),
            side,
        );
        if app.spectrum_running && !app.studio.prefs.eco {
            super::instrument::spectrum(
                app,
                ui.painter(),
                Rect::from_min_size(at + vec2(0., 52.), vec2(side, 40.)),
            );
        }
    }
    if !app.np_open {
        return;
    }
    let head = column.with_max_y(column.top() + 34.);
    config(app, ui, head);
    let sync = app.lyric_choice().is_some_and(|l| l.sync != Sync::None);
    let label = if small {
        &track.title
    } else if sync {
        "SYNCED LYRICS"
    } else {
        crate::tr!("signal-lyrics")
    };
    ui.painter().circle_filled(
        head.left_center() + vec2(4., 0.),
        3.,
        if sync {
            app.accent_color()
        } else {
            theme::text_dim()
        },
    );
    widgets::text_at(
        ui,
        head.min + vec2(16., 8.),
        label,
        if small {
            theme::semibold(14.)
        } else {
            FontId::monospace(12.)
        },
        theme::text(),
        (head.width() - 146.).max(40.),
    );
    if sync && (app.studio.view.manual || !app.studio.prefs.follow) {
        let rect = Rect::from_center_size(head.right_center() - vec2(84., 0.), vec2(94., 28.));
        let btn = console::hit(
            ui,
            rect,
            ui.scope_id().with("return"),
            "Return to current line",
        );
        ui.painter().rect_filled(rect, 14., theme::text());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Live lyrics",
            theme::semibold(12.),
            theme::on_text(),
        );
        if btn.clicked() {
            app.studio.view.manual = false;
            app.studio.prefs.follow = true;
            app.studio.seek();
        }
    }
    ui.painter().hline(
        head.x_range(),
        head.bottom() + 3.,
        egui::Stroke::new(1., theme::glass(0.15)),
    );
    let mut rect = column.with_min_y(head.bottom() + 10.);
    let Some((id, set)) = app.lyrics.take() else {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            crate::tr!("player-loading-lyrics"),
            theme::regular(16.),
            theme::text_dim(),
        );
        return;
    };
    let chosen = app
        .lyric_prefs
        .choose(&id, &set)
        .and_then(|p| set.get(p))
        .or_else(|| app.lyrics_custom.then(|| set.sources.first()).flatten());
    let mut retry = false;
    if let Some(l) = chosen.filter(|l| !l.lines.is_empty()) {
        if rect.height() > 130. {
            let foot = rect.with_min_y(rect.bottom() - 25.);
            rect = rect.with_max_y(foot.top() - 6.);
            if let Some(c) = l.unison.as_ref() {
                let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(foot));
                nowplaying::unison_credit(&mut sub, c);
            } else {
                ui.painter().text(
                    foot.left_center(),
                    Align2::LEFT_CENTER,
                    l.provider.name(),
                    theme::regular(12.),
                    theme::text_dim(),
                );
            }
        }
        lines(app, ui, rect, &id, l, now);
    } else {
        let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        sub.set_clip_rect(ui.clip_rect().intersect(rect));
        sub.add_space((rect.height() * 0.5 - 46.).max(0.));
        sub.vertical_centered(|ui| {
            let msg = if set.instrumental {
                "Instrumental"
            } else if set.incomplete {
                "Couldn’t load lyrics"
            } else {
                crate::tr!("player-no-lyrics")
            };
            ui.label(egui::RichText::new(msg).font(theme::semibold(21.)));
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                ui.add_space((rect.width() / 2. - 100.).max(0.));
                retry = ui.button("Retry").clicked();
                if ui.button(crate::tr!("player-search-lyrics")).clicked() {
                    app.open_manual_lyrics_dialog();
                }
            });
        });
    }
    app.lyrics = Some((id, set));
    if retry && let Some(track) = app.playing_track().cloned() {
        app.ask_lyrics_now(track);
    }
}

fn lines(app: &mut App, ui: &mut Ui, r: Rect, id: &str, l: &Lyrics, now: f64) {
    let synced = l.sync != Sync::None;
    let offset = app.lyric_prefs.offset(id, l.provider, l.sync == Sync::Word);
    let pos = app.audio.status.position_smooth().as_secs_f64()
        - app.audio.status.lyric_latency().as_secs_f64()
        - offset;
    let ms = (pos * 1000.).floor() as i64 - i64::from(app.studio.prefs.offset);
    let roman = app.romanize_lyrics(l);
    let trans = app.show_trans && !app.lyric_prefs.skips_translation(l.language.as_deref());
    let target = app.lyric_prefs.target_for(l.language.as_deref());
    let extras = app
        .lyrics_extras
        .as_ref()
        .filter(|x| x.video_id == id && x.source == l.provider.key() && x.asked_target == target);
    let accent = app.accent_color();
    let glow_color = theme::lerp_color(Color32::from_rgb(255, 246, 230), app.cover_accent(), 0.35);
    let live = app.is_live();
    let p = &app.studio.prefs;
    let v = &mut app.studio.view;
    let size = (p.size.clamp(22., 36.) * (r.width() / 465.).clamp(0.85, 1.07)).round();
    let width = (r.width() - 46.).max(40.);
    let key = egui::Id::unique((
        id,
        l.provider,
        l.lines.as_ptr() as usize,
        width as i32,
        r.height() as i32,
        size as i32,
        theme::fonts_generation(),
        (
            roman,
            trans,
            app.roman_only,
            target,
            extras.map(|x| x.extras.lines_hash),
        ),
    ));
    let first = v.key != Some(key);
    let pad = if synced { r.height() * 0.46 } else { 6. };
    if first {
        *v = View {
            manual: v.manual,
            y: v.y,
            key: Some(key),
            snap: true,
            tops: (0..=l.lines.len())
                .map(|i| i as f32 * size * 2.18)
                .collect(),
            ..Default::default()
        };
    }
    let motion = if p.eco || theme::anim_off() {
        0.
    } else {
        (theme::motion_amount() * p.intensity).clamp(0., 1.)
    };
    let idx = if synced {
        current(&l.lines, ms, v.active)
    } else {
        None
    };
    let jump = v.snap
        || v.last_ms
            .is_some_and(|old| (ms - old).abs() > 650 || ms < old - 80);
    v.last_ms = Some(ms);
    let changed = v.active != idx;
    if changed {
        v.previous = v.active;
        v.active = idx;
        v.changed = if jump { now - 1. } else { now };
    }
    let manual = ui.rect_contains_pointer(r)
        && ui.input(|i| i.smooth_scroll_delta.y != 0. || i.pointer.is_decidedly_dragging());
    if manual {
        v.manual = true;
    }
    let follow = synced && p.follow && !v.manual;
    if !follow || jump || motion == 0. {
        v.slide = None;
    }
    let anchor = idx.unwrap_or(0);
    // Measure wrapped rows only near the viewport, plus the destination after a seek.
    let visible = v
        .tops
        .partition_point(|y| *y < v.y)
        .saturating_sub(1)
        .min(l.lines.len() - 1);
    let radius = (r.height() / size).ceil() as usize + 4;
    let around = |i: usize| i.saturating_sub(radius)..(i + radius).min(l.lines.len());
    let destination = if follow { anchor } else { visible };
    if v.measured != Some((visible, destination)) {
        v.measured = Some((visible, destination));
        let mut changes = Vec::new();
        if v.rows.len() > radius * 6 {
            v.rows
                .retain(|i, _| around(visible).contains(i) || around(destination).contains(i));
        }
        for i in around(visible).chain(around(destination)) {
            if v.rows.contains_key(&i) {
                continue;
            }
            let line = &l.lines[i];
            let ro = if roman {
                line.romanization
                    .as_deref()
                    .or_else(|| extras?.extras.roman.get(i)?.as_deref())
            } else {
                None
            };
            let tr = if trans {
                super::lyric_prefs::shipped_translation(
                    line,
                    extras.map_or(target, |x| x.target.as_str()),
                )
                .or_else(|| extras?.extras.trans.get(i)?.as_deref())
            } else {
                None
            };
            let words = if line.instrumental {
                "•  •  •"
            } else if app.roman_only {
                ro.unwrap_or(&line.text)
            } else {
                &line.text
            };
            let layout = |s: &str, font: &str, pt: f32| {
                ui.painter().layout(
                    s.to_owned(),
                    FontId::new(pt, egui::FontFamily::Name(font.to_owned().into())),
                    Color32::PLACEHOLDER,
                    width,
                )
            };
            let small = layout(words, "geist-3", size * 0.80);
            let large = if synced {
                layout(words, "geist-1", size)
            } else {
                small.clone()
            };
            let text = [ro.filter(|_| !app.roman_only), tr]
                .into_iter()
                .flatten()
                .filter(|s| !s.is_empty() && *s != words)
                .collect::<Vec<_>>()
                .join("\n");
            let extra = (!text.is_empty()).then(|| layout(&text, "geist-0", size * 0.59));
            let height = large.size().y.max(small.size().y)
                + size * 0.88
                + extra.as_ref().map_or(0., |g| g.size().y + 6.);
            let delta = height - (v.tops[i + 1] - v.tops[i]);
            if delta.abs() > 0.5 {
                changes.push((i, delta));
                if i < visible && !first {
                    v.y += delta;
                }
            }
            v.rows.insert(
                i,
                Row {
                    small,
                    large,
                    extra,
                },
            );
        }
        // Batch all corrections into one prefix pass, even for an hour-long transcript.
        changes.sort_unstable_by_key(|c| c.0);
        let mut sum = 0.;
        for (n, &(i, delta)) in changes.iter().enumerate() {
            sum += delta;
            let end = changes.get(n + 1).map_or(l.lines.len(), |c| c.0);
            for y in &mut v.tops[i + 1..=end] {
                *y += sum;
            }
        }
    }
    let dest = (v.tops[anchor] + v.tops[anchor + 1]) * 0.5;
    if follow && (changed || jump || (v.y - dest).abs() > 0.75 && v.slide.is_none()) {
        if jump || motion == 0. || anchor.abs_diff(visible) > 4 {
            v.y = dest;
            v.slide = None;
        } else {
            v.slide = Some(Slide {
                from: v.y,
                to: dest,
                start: now,
            });
        }
    }
    let mut area = egui::ScrollArea::vertical()
        .id_salt(("studio-text", key))
        .auto_shrink(false)
        .min_scrolled_height(0.);
    if let Some(slide) = &v.slide {
        let (y, more) = slide.sample(now, 0.255 * motion);
        v.y = y;
        if more {
            ui.ctx().request_repaint();
        } else {
            v.slide = None;
        }
    }
    if follow || first {
        area = area.vertical_scroll_offset(v.y);
    }
    v.snap = false;
    let mut column = ui.new_child(egui::UiBuilder::new().max_rect(r));
    column.set_clip_rect(ui.clip_rect().intersect(r));
    let fade = if motion > 0. {
        ((now - v.changed) as f32 / (console::motion::LAYOUT * motion)).clamp(0., 1.)
    } else {
        1.
    };
    if fade < 1. {
        ui.ctx().request_repaint();
    }
    let fade = fade * fade * (3. - 2. * fade);
    let out = area.show_viewport(&mut column, |ui, view| {
        let layer = ui.painter().layer_id();
        let first_shape = (synced && !p.eco).then(|| {
            ui.ctx().graphics(|g| {
                g.get(layer)
                    .map_or(egui::layers::ShapeIdx(0), |list| list.next_idx())
            })
        });
        let base = ui.min_rect().min;
        ui.set_height(v.tops[l.lines.len()] + if synced { r.height() } else { 12. });
        let start = v
            .tops
            .partition_point(|y| *y + pad < view.min.y)
            .saturating_sub(1);
        for i in start..l.lines.len() {
            if v.tops[i] + pad > view.max.y {
                break;
            }
            let Some(row) = v.rows.get(&i) else {
                ui.ctx().request_repaint();
                continue;
            };
            let active = idx == Some(i);
            let emphasis = if active {
                fade
            } else if v.previous == Some(i) {
                1. - fade
            } else {
                0.
            };
            let g = if emphasis > 0. || active {
                &row.large
            } else {
                &row.small
            };
            let scale =
                if emphasis > 0. && emphasis < 1. && row.large.rows.len() == row.small.rows.len() {
                    0.8 + 0.2 * emphasis
                } else {
                    1.
                };
            let y = base.y + pad + (v.tops[i] + v.tops[i + 1]) * 0.5;
            let hit = Rect::from_center_size(
                pos2(r.center().x, y),
                vec2(r.width() - 20., v.tops[i + 1] - v.tops[i]),
            );
            let mut ink = if !synced {
                theme::text()
            } else if idx.is_some_and(|a| i < a) {
                theme::text_dim()
            } else {
                theme::lerp_color(theme::text_dim(), theme::text(), 0.42)
            };
            if synced && !live {
                let btn = console::hit(ui, hit, ui.scope_id().with(("line", i)), &l.lines[i].text);
                if btn.clicked() {
                    app.actions.push(Action::Seek(
                        ((l.lines[i].start as f64 / 1000. + offset + p.offset as f64 / 1000.)
                            .max(0.)) as f32,
                    ));
                    v.manual = false;
                    v.snap = true;
                }
                if btn.hovered() {
                    ink = theme::text();
                }
            }
            if active || emphasis > 0. {
                ink = theme::lerp_color(
                    ink,
                    if theme::light() {
                        theme::text()
                    } else {
                        Color32::from_rgb(250, 248, 242)
                    },
                    emphasis,
                );
                ui.painter()
                    .circle_filled(pos2(r.left() + 4., y), 3. * emphasis, accent);
            }
            let x = |w: f32| {
                if p.center {
                    r.center().x - w * 0.5
                } else {
                    r.left() + 18.
                }
            };
            let top =
                y - (g.size().y * scale + row.extra.as_ref().map_or(0., |e| e.size().y + 6.)) * 0.5;
            let at = pos2(x(g.size().x * scale), top);
            let painter = ui.painter();
            if !p.eco && console::profile::decorative() && emphasis > 0. && !l.lines[i].instrumental
            {
                if let Some((tex, mask, uv)) = app.lyric_view.studio_mask(ui.ctx(), g) {
                    let glow =
                        Rect::from_min_size(at + mask.min.to_vec2() * scale, mask.size() * scale);
                    painter.image(
                        tex,
                        glow.translate(vec2(0., 4.)),
                        uv,
                        Color32::from_black_alpha((230. * emphasis) as u8),
                    );
                    painter.image(
                        tex,
                        glow,
                        uv,
                        theme::with_alpha(glow_color, 0.64 * emphasis),
                    );
                }
                let shadow = Color32::from_black_alpha((150. * emphasis) as u8);
                super::karaoke::studio_scale(painter, g, at + vec2(0., 1.6), scale, shadow);
            }
            if scale < 1. {
                super::karaoke::studio_scale(painter, g, at, scale, ink);
            } else {
                painter.galley(at, g.clone(), ink);
            }
            if let Some(e) = &row.extra {
                ui.painter().galley(
                    pos2(x(e.size().x), top + g.size().y * scale + 6.),
                    e.clone(),
                    theme::text_dim(),
                );
            }
        }
        if let Some(first) = first_shape {
            super::karaoke::fade_edges(ui.ctx(), layer, first, r, size);
        }
    });
    v.y = out.state.clamped_offset().y;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_pauses_seeks_and_track_changes() {
        let rows: Vec<_> = (1..=100_000)
            .map(|i| Line {
                start: i * 1000,
                ..Default::default()
            })
            .collect();
        let mut previous = None;
        for (ms, expected) in [
            (-200, None),
            (999, None),
            (1000, Some(0)),
            (1000, Some(0)),
            (1999, Some(0)),
            (2000, Some(1)),
            (99_999_000, Some(99_998)),
            (4001, Some(3)),
            (200, None),
        ] {
            previous = current(&rows, ms, previous);
            assert_eq!(previous, expected);
        }
        assert_eq!(current(&[], 1000, Some(100)), None);
        assert_eq!(current(&rows[..1], 1000, Some(100)), Some(0));
    }
    #[test]
    fn compact_windows_and_reduced_motion() {
        for (w, h, compact) in [
            (420., 580., true),
            (1300., 200., true),
            (800., 580., false),
            (300., 320., true),
        ] {
            assert_eq!(
                narrow(Rect::from_min_size(egui::Pos2::ZERO, vec2(w, h))),
                compact
            );
        }
        let movement = Slide {
            start: 0.,
            from: 400.,
            to: 100.,
        };
        assert_eq!(movement.sample(0., 0.), (100., false));
        let mut y = 400.;
        for n in 0..=25 {
            let (next, _) = movement.sample(n as f64 / 100., 0.23);
            assert!((100.0..=y).contains(&next));
            y = next;
        }
        assert_eq!(y, 100.);
    }
    #[test]
    fn preferences_persist_without_scroll_or_track_state() {
        let mut s = Studio::default();
        s.prefs.eco = true;
        s.prefs.offset = -125;
        s.view.manual = true;
        let next = Studio::load(Some(s.save()));
        assert!(next.prefs.eco && !next.view.manual);
        assert_eq!(next.prefs.offset, -125);
    }
}
