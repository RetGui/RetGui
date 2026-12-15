use std::time::Duration;

use objc2_foundation::{NSUserDefaults, ns_string};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use super::FALLBACK_CURSOR_BLINK_INTERVAL;

pub(super) fn cursor_blink_interval() -> Option<Duration> {
    if prefers_steady_cursor() {
        return None;
    }

    let defaults = NSUserDefaults::standardUserDefaults();
    let on = defaults.integerForKey(ns_string!("NSTextInsertionPointBlinkPeriodOn"));
    let off = defaults.integerForKey(ns_string!("NSTextInsertionPointBlinkPeriodOff"));
    // AppKit stores the two halves separately. Preserve the full cycle with equal toggles.
    match (on, off) {
        (60_001.., _) => None, // A very long on time conventionally disables blinking.
        (1.., 1..) => Some(Duration::from_millis(on as u64 + off as u64) / 2),
        (1.., 0) => Some(Duration::from_millis(on as u64)),
        (0, 1..) => Some(Duration::from_millis(off as u64)),
        _ => Some(FALLBACK_CURSOR_BLINK_INTERVAL),
    }
}

fn prefers_steady_cursor() -> bool {
    // Resolve this macOS 15 accessibility setting at runtime so older systems can still launch.
    type Preference = unsafe extern "C-unwind" fn() -> objc2::runtime::Bool;
    // SAFETY: Load only Apple's system framework and call its parameterless BOOL
    // getter with the library held alive for the duration of the call.
    unsafe {
        let Ok(library) = libloading::Library::new("/System/Library/Frameworks/Accessibility.framework/Accessibility")
        else {
            return false;
        };
        library
            .get::<Preference>(c"AXPrefersNonBlinkingTextInsertionIndicator")
            .is_ok_and(|get| get().as_bool())
    }
}

pub(super) fn is_live_resize(window: &dyn Window) -> bool {
    let Ok(handle) = window.window_handle() else {
        return false;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return false;
    };
    // SAFETY: the borrowed winit window owns the NSView. This helper is called
    // only from GUI-thread frame construction, never from the render worker.
    let view = unsafe { &*handle.ns_view.as_ptr().cast::<objc2_app_kit::NSView>() };
    view.inLiveResize()
}
