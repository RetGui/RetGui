#![cfg(target_os = "android")]
use rude::rude_set_android_app;
use rude::winit::platform::android::activity::AndroidApp;

use rude_builder::{CalendarBuilder, DropdownBuilder, ElementBuilder, ImageBuilder, RadioBuilder, SliderBuilder, TextBuilder, TextInputBuilder, TinyVgBuilder};

use crate::counter::main;

#[path = "main.rs"]
mod counter;

#[unsafe(no_mangle)]
pub unsafe fn android_main(app: AndroidApp) {
    rude_set_android_app(app);
    main();
}
