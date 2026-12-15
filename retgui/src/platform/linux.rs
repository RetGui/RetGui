use std::process::{Command, Output};
use std::str::FromStr;
use std::sync::OnceLock;
use std::time::Duration;

use super::{FALLBACK_CURSOR_BLINK_INTERVAL, FALLBACK_DOUBLE_CLICK_INTERVAL};

static DOUBLE_CLICK_INTERVAL: OnceLock<Duration> = OnceLock::new();
static CURSOR_BLINK_INTERVAL: OnceLock<Option<Duration>> = OnceLock::new();

/// Desktop helpers can block. Keep the event loop independent of their response.
pub(crate) fn load_desktop_settings() {
    let _ = std::thread::Builder::new().spawn(|| {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let is_desktop = |target| desktop.split(':').any(|name| name.eq_ignore_ascii_case(target));
        let kde = is_desktop("KDE");
        if !kde && !is_desktop("GNOME") {
            return;
        }

        DOUBLE_CLICK_INTERVAL.get_or_init(|| {
            let millis = if kde {
                kde_setting("DoubleClickInterval", "400")
            } else {
                gnome_setting("org.gnome.desktop.peripherals.mouse", "double-click")
            };
            millis
                .map(Duration::from_millis)
                .unwrap_or(FALLBACK_DOUBLE_CLICK_INTERVAL)
        });
        CURSOR_BLINK_INTERVAL.get_or_init(|| {
            let cycle = if kde {
                kde_setting::<i32>("CursorBlinkRate", "1000").map(|ms| if ms > 0 { ms.clamp(200, 2000) } else { 0 })
            } else if gnome_setting("org.gnome.desktop.interface", "cursor-blink") == Some(false) {
                return None;
            } else {
                gnome_setting("org.gnome.desktop.interface", "cursor-blink-time")
            };
            blink_interval(cycle)
        });
    });
}

pub(super) fn double_click_interval() -> Duration {
    DOUBLE_CLICK_INTERVAL
        .get()
        .copied()
        .unwrap_or(FALLBACK_DOUBLE_CLICK_INTERVAL)
}

pub(super) fn cursor_blink_interval() -> Option<Duration> {
    CURSOR_BLINK_INTERVAL
        .get()
        .copied()
        .unwrap_or(Some(FALLBACK_CURSOR_BLINK_INTERVAL))
}

fn blink_interval(cycle_ms: Option<i32>) -> Option<Duration> {
    match cycle_ms {
        Some(..=0) => None,
        Some(ms) => Some(Duration::from_millis(ms as u64) / 2),
        None => Some(FALLBACK_CURSOR_BLINK_INTERVAL),
    }
}

fn kde_setting<T: FromStr>(key: &str, default: &str) -> Option<T> {
    let args = [
        "--file",
        "kdeglobals",
        "--group",
        "KDE",
        "--key",
        key,
        "--default",
        default,
    ];
    parse_setting(
        Command::new("kreadconfig6")
            .args(args)
            .output()
            .or_else(|_| Command::new("kreadconfig5").args(args).output())
            .ok()?,
    )
}

fn gnome_setting<T: FromStr>(schema: &str, key: &str) -> Option<T> {
    parse_setting(Command::new("gsettings").args(["get", schema, key]).output().ok()?)
}

fn parse_setting<T: FromStr>(output: Output) -> Option<T> {
    if !output.status.success() {
        return None;
    }
    std::str::from_utf8(&output.stdout).ok()?.trim().parse().ok()
}
