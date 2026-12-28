//! Native ISO PHASE Motion preferences. System preferences always win.
use crate::theme;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
static SYSTEM_REDUCED: AtomicBool = AtomicBool::new(false);
static EFFECTS: AtomicBool = AtomicBool::new(true);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Profile {
    #[default]
    Fluid,
    Minimal,
    Reduced,
}

impl Profile {
    pub(crate) fn load(key: Option<String>) -> Self {
        match key.as_deref() {
            Some("minimal") => Self::Minimal,
            Some("reduced") => Self::Reduced,
            _ => Self::Fluid,
        }
    }
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Fluid => "fluid",
            Self::Minimal => "minimal",
            Self::Reduced => "reduced",
        }
    }
    fn values(self, speed: f32, amount: f32, system: bool) -> (f32, f32) {
        if system || self == Self::Reduced || speed >= theme::ANIM_OFF || amount <= 0. {
            return (theme::ANIM_OFF, 0.);
        }
        if self == Self::Minimal {
            ((speed * 1.75).min(4.), amount * 0.35)
        } else {
            (speed, amount)
        }
    }
    pub(crate) fn apply(self, ctx: &egui::Context, speed: f32, amount: f32) {
        let (speed, amount) = self.values(speed, amount, system_reduced());
        theme::set_anim_speed(ctx, speed);
        theme::set_motion_amount(amount);
        EFFECTS.store(self == Self::Fluid && amount > 0., Relaxed);
    }
}

pub(crate) fn decorative() -> bool {
    EFFECTS.load(Relaxed) && !theme::anim_off()
}
pub(crate) fn system_reduced() -> bool {
    SYSTEM_REDUCED.load(Relaxed)
}

pub(crate) fn detect(ctx: &egui::Context) {
    #[cfg(target_os = "linux")]
    {
        let ctx = ctx.clone();
        let _ = std::thread::Builder::new()
            .name("motion-preference".into())
            .spawn(move || {
                let root = std::env::var_os("XDG_CONFIG_HOME")
                    .map(std::path::PathBuf::from)
                    .or_else(|| {
                        std::env::var_os("HOME")
                            .map(|h| std::path::PathBuf::from(h).join(".config"))
                    });
                let reduced = root.is_some_and(|dir| {
                    ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini", "kdeglobals"]
                        .iter()
                        .any(|path| {
                            std::fs::read_to_string(dir.join(path))
                                .is_ok_and(|s| s.lines().any(disabled))
                        })
                }) || std::process::Command::new("gsettings")
                    .args(["get", "org.gnome.desktop.interface", "enable-animations"])
                    .output()
                    .is_ok_and(|v| v.status.success() && v.stdout.trim_ascii() == b"false");
                SYSTEM_REDUCED.store(reduced, Relaxed);
                if reduced {
                    ctx.request_repaint();
                }
            });
    }
    #[cfg(not(target_os = "linux"))]
    let _ = ctx;
}

#[cfg(target_os = "linux")]
fn disabled(line: &str) -> bool {
    let Some((key, value)) = line.split_once('=') else {
        return false;
    };
    match key.trim() {
        "gtk-enable-animations" => matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "no"
        ),
        "AnimationDurationFactor" => value.trim().parse::<f32>() == Ok(0.),
        _ => false,
    }
}

#[test]
fn profiles_round_trip_and_respect_accessibility() {
    for p in [Profile::Fluid, Profile::Minimal, Profile::Reduced] {
        assert_eq!(Profile::load(Some(p.key().into())), p);
        assert_eq!(p.values(1., 1., true), (theme::ANIM_OFF, 0.));
        assert_eq!(p.values(theme::ANIM_OFF, 1., false).1, 0.);
    }
    assert_eq!(Profile::Minimal.values(1., 1., false), (1.75, 0.35));
    assert_eq!(Profile::Reduced.values(1., 1., false).1, 0.);
    #[cfg(target_os = "linux")]
    {
        assert!(disabled("gtk-enable-animations = False"));
        assert!(disabled("AnimationDurationFactor=0.0"));
        assert!(!disabled("#gtk-enable-animations=false"));
    }
}
