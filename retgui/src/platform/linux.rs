use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use super::FALLBACK_DOUBLE_CLICK_INTERVAL;

static INTERVAL: OnceLock<Duration> = OnceLock::new();

/// Desktop helpers can block. Keep the event loop independent of their response.
pub(crate) fn load_double_click_interval() {
    let _ = std::thread::Builder::new().spawn(|| {
        INTERVAL.get_or_init(|| desktop_interval().unwrap_or(FALLBACK_DOUBLE_CLICK_INTERVAL));
    });
}

pub(super) fn double_click_interval() -> Duration {
    INTERVAL.get().copied().unwrap_or(FALLBACK_DOUBLE_CLICK_INTERVAL)
}

fn desktop_interval() -> Option<Duration> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok()?;
    let output = if desktop.split(':').any(|name| name.eq_ignore_ascii_case("KDE")) {
        let args = [
            "--file",
            "kdeglobals",
            "--group",
            "KDE",
            "--key",
            "DoubleClickInterval",
            "--default",
            "400",
        ];
        Command::new("kreadconfig6")
            .args(args)
            .output()
            .or_else(|_| Command::new("kreadconfig5").args(args).output())
            .ok()?
    } else if desktop.split(':').any(|name| name.eq_ignore_ascii_case("GNOME")) {
        Command::new("gsettings")
            .args(["get", "org.gnome.desktop.peripherals.mouse", "double-click"])
            .output()
            .ok()?
    } else {
        return None;
    };
    if !output.status.success() {
        return None;
    }
    let millis = std::str::from_utf8(&output.stdout).ok()?.trim().parse().ok()?;
    Some(Duration::from_millis(millis))
}
