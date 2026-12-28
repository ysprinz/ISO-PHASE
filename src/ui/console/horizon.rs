//! One playback surface. Only its painted bounds and child targets move.
use crate::theme;
use egui::{Rect, Ui, Vec2, pos2, vec2};
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub(crate) enum Mode {
    #[default]
    Adaptive,
    Expanded,
    Compact,
}
impl Mode {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Adaptive => "adaptive",
            Self::Expanded => "expanded",
            Self::Compact => "compact",
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Adaptive => crate::tr!("horizon-adaptive"),
            Self::Expanded => crate::tr!("horizon-expanded"),
            Self::Compact => crate::tr!("horizon-compact"),
        }
    }
}
#[derive(Default)]
pub(crate) struct Horizon {
    pub(super) chroma: super::chroma::Chroma,
    pub mode: Mode,
    pub delay: u32,
    pub pinned: bool,
    pub extended: bool,
    open: bool,
    suppressed: bool,
    since: Option<f64>,
    dragging: bool,
    previous: Option<Rect>,
}
impl Horizon {
    pub fn load(mode: Option<String>, old: bool, delay: Option<String>) -> Self {
        let mode = match mode.as_deref() {
            Some("expanded") => Mode::Expanded,
            Some("compact") => Mode::Compact,
            None if old => Mode::Compact,
            _ => Mode::Adaptive,
        };
        Self {
            mode,
            delay: delay
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(500)
                .clamp(200, 1500),
            ..Default::default()
        }
    }
    pub fn expand(&mut self) {
        self.open = true;
        self.suppressed = false;
        self.since = None;
    }
    pub fn dismiss(&mut self) -> bool {
        if self.extended {
            self.extended = false;
            return true;
        }
        if !self.open || self.mode == Mode::Expanded {
            return false;
        }
        self.open = false;
        self.pinned = false;
        self.suppressed = true;
        self.since = None;
        true
    }
    fn update(&mut self, now: f64, inside: bool, held: bool, focus: bool) -> Option<f64> {
        if !inside && !focus {
            self.suppressed = false;
        }
        if self.mode == Mode::Expanded
            || self.pinned
            || held
            || (focus && self.mode == Mode::Adaptive && !self.suppressed)
        {
            self.expand();
            return None;
        }
        if self.suppressed || inside == self.open || (!self.open && self.mode == Mode::Compact) {
            self.since = None;
            return None;
        }
        let delay = if inside {
            0.1
        } else {
            self.delay as f64 / 1000.
        };
        let left = *self.since.get_or_insert(now) + delay - now;
        if left > 0. {
            return Some(left);
        }
        self.open = inside;
        self.since = None;
        None
    }
    pub fn surface(
        &mut self,
        ui: &Ui,
        slot: Rect,
        now: f64,
        queue: bool,
        seeking: bool,
    ) -> (Rect, f32) {
        let ctx = ui.ctx();
        let rest = Rect::from_center_size(
            slot.center_bottom() - vec2(0., super::chroma::HEIGHT / 2.),
            vec2(slot.width().min(328.), super::chroma::HEIGHT),
        );
        let last = self.previous.unwrap_or(rest);
        let (pointer, down, pressed, keyboard) = ui.input(|i| {
            (
                i.pointer.hover_pos(),
                i.pointer.any_down(),
                i.pointer.any_pressed(),
                i.key_pressed(egui::Key::Tab),
            )
        });
        let inside =
            pointer.is_some_and(|p| last.expand(if self.open { 9. } else { 1. }).contains(p));
        if pressed {
            self.dragging = inside;
        }
        if !down {
            self.dragging = false;
        }
        let focus = ctx
            .memory(|m| m.focused())
            .and_then(|id| ctx.read_response(id))
            .is_some_and(|response| {
                response.layer_id == ui.layer_id() && last.contains(response.rect.center())
            });
        let popup = egui::Popup::is_any_open(ctx);
        // Keep a compact play/next target under a pressed pointer.
        if !self.open && self.dragging {
            self.since = None;
        }
        // The orbit must stay still when a listener aims at the play button or scrubs.
        let orbit = rest.right_center() - vec2(super::chroma::OFFSET, 0.);
        let aiming =
            !self.open && pointer.is_some_and(|p| p.distance(orbit) <= super::chroma::RADIUS + 5.);
        let hold = queue || self.open && (self.dragging || seeking || popup || focus);
        if let Some(wait) = self.update(
            now,
            inside && !aiming && (self.open || !self.dragging),
            hold,
            focus && keyboard,
        ) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        let k = super::motion::spring(
            ctx,
            egui::Id::unique("horizon-width"),
            f32::from(self.open),
            if self.open { 0.26 } else { 0.22 },
        )
        .clamp(0., 1.);
        let r = rest.lerp_towards(&slot, k);
        self.previous = Some(r);
        (r, k)
    }
}
pub(crate) fn ticks(ui: &Ui, rect: Rect, fraction: f32, expanded: f32, hover: f32) {
    let cursor = rect.left() + fraction * rect.width();
    let p = ui.painter();
    let ink = theme::text();
    if expanded > 0. {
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
            let tick = Rect::from_center_size(
                pos2(x, rect.center().y),
                vec2(1.2, (h + 3. * hover) * expanded),
            );
            let color = if x <= cursor { ink } else { theme::glass(0.30) };
            mesh.add_colored_rect(tick, color.gamma_multiply(expanded));
        }
        p.add(mesh);
    }
    p.rect_filled(
        Rect::from_center_size(
            pos2(cursor, rect.center().y),
            Vec2::new(2., 3. + expanded * (12. + hover * 3.)),
        ),
        0.,
        theme::with_alpha(theme::RED, expanded),
    );
}
#[test]
fn intent_delay_pin_and_reentry() {
    let mut h = Horizon::load(None, false, None);
    assert!(h.update(0., true, false, false).is_some());
    h.update(0.08, false, false, false);
    assert!(!h.open);
    h.update(1., true, false, false);
    h.update(1.1, true, false, false);
    assert!(h.open);
    h.update(1.2, false, false, false);
    h.update(1.55, true, false, false);
    h.update(2., false, true, false);
    assert!(h.open);
    h.update(3., false, false, false);
    h.update(3.6, false, false, false);
    assert!(!h.open);
    h.pinned = true;
    h.update(4., false, false, false);
    assert!(h.open);
    assert!(h.dismiss());
    h.update(5., true, false, false);
    assert!(!h.open);
}
#[test]
fn modes_restore_without_losing_legacy_choice() {
    let mut h = Horizon::load(None, true, None);
    h.update(0., true, false, false);
    h.update(1., true, false, false);
    assert!(!h.open);
    h.expand();
    assert!(h.open);
    for mode in [Mode::Adaptive, Mode::Expanded, Mode::Compact] {
        let mut h = Horizon::load(Some(mode.key().into()), true, Some("99999".into()));
        assert_eq!(h.mode, mode);
        assert_eq!(h.delay, 1500);
        h.update(0., false, false, true);
        assert_eq!(h.open, mode != Mode::Compact);
    }
}
