use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use winit::window::Window;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub(crate) use linux::load_desktop_settings;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(not(any(windows, target_os = "macos")))]
const FALLBACK_DOUBLE_CLICK_INTERVAL: Duration = Duration::from_millis(500);
const FALLBACK_CURSOR_BLINK_INTERVAL: Duration = Duration::from_millis(500);

pub(crate) fn cursor_blink_interval() -> Option<Duration> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::GetCaretBlinkTime;
        // SAFETY: This queries a system setting and has no preconditions.
        match unsafe { GetCaretBlinkTime() } {
            0 => Some(FALLBACK_CURSOR_BLINK_INTERVAL),
            u32::MAX => None, // INFINITE
            millis => Some(Duration::from_millis(millis.into())),
        }
    }
    #[cfg(target_os = "macos")]
    {
        macos::cursor_blink_interval()
    }
    #[cfg(target_os = "linux")]
    {
        linux::cursor_blink_interval()
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        Some(FALLBACK_CURSOR_BLINK_INTERVAL)
    }
}

pub(crate) fn double_click_interval() -> Duration {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
        // SAFETY: This queries a system setting and has no preconditions.
        Duration::from_millis(unsafe { GetDoubleClickTime() }.into())
    }
    #[cfg(target_os = "macos")]
    {
        Duration::from_secs_f64(objc2_app_kit::NSEvent::doubleClickInterval())
    }
    #[cfg(target_os = "linux")]
    {
        linux::double_click_interval()
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        FALLBACK_DOUBLE_CLICK_INTERVAL
    }
}

/// Logical pixels per line reported by winit for a vertical wheel event.
#[cfg(windows)]
pub(crate) fn wheel_line_height(line_height: f32, page_height: f32) -> f32 {
    use windows::Win32::UI::WindowsAndMessaging::{SPI_GETWHEELSCROLLLINES, SystemParametersInfoW};

    const WHEEL_PAGESCROLL: u32 = u32::MAX;
    let mut lines = 0u32;
    // SAFETY: SPI_GETWHEELSCROLLLINES writes one UINT to the supplied pointer.
    let result = unsafe {
        SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, Some((&raw mut lines).cast()), Default::default())
    };
    if result.is_err() {
        return line_height;
    }

    // winit already scales LineDelta by the user's line count. In page mode
    // its Win32 backend reports three lines per notch instead.
    match lines {
        0 => 0.0,
        WHEEL_PAGESCROLL => page_height / 3.0,
        _ => line_height.min(page_height / lines as f32),
    }
}

#[cfg(not(windows))]
pub(crate) fn wheel_line_height(line_height: f32, _page_height: f32) -> f32 {
    line_height
}

/// Maximum movement on each axis, in logical pixels.
pub(crate) fn double_click_tolerance(scale_factor: f64) -> (f64, f64) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXDOUBLECLK, SM_CYDOUBLECLK};
        // SAFETY: Both indices query the size of the system's double-click rectangle.
        let (width, height) = unsafe { (GetSystemMetrics(SM_CXDOUBLECLK), GetSystemMetrics(SM_CYDOUBLECLK)) };
        (
            width as f64 / (2.0 * scale_factor),
            height as f64 / (2.0 * scale_factor),
        )
    }
    #[cfg(not(windows))]
    {
        let _ = scale_factor;
        (5.0, 5.0)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synchronize_presentation(window: Option<&dyn Window>) -> bool {
    #[cfg(target_os = "macos")]
    return window.is_some_and(macos::is_live_resize);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
        false
    }
}
