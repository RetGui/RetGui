mod slider_draw;
mod slider_element;
mod slider_logic;

pub use slider_element::{Slider, SliderDirection};

pub(crate) use slider_element::SliderInner;

// Native HTML media controls expose elapsed time as the value and total
// time as a separate description, so seeking only reads the new position.
// https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/modules/media_controls/elements/media_control_timeline_element.cc
#[cfg(any(feature = "audio", feature = "video"))]
pub(super) fn seek_value_text(position: f64, _duration: f64) -> String {
    format!("Elapsed time: {}", time_label(position))
}

#[cfg(any(feature = "audio", feature = "video"))]
pub(super) fn time_label(time: f64) -> String {
    let seconds = time as u64;
    if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}
