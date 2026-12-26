#![cfg(target_os = "android")]
use craft::craft_set_android_app;
use craft::winit::platform::android::activity::AndroidApp;

use craft_builder::{CalendarBuilder, DropdownBuilder, ElementBuilder, ImageBuilder, RadioBuilder, SliderBuilder, TextBuilder, TextInputBuilder, TinyVgBuilder};

use crate::counter::main;

#[path = "main.rs"]
mod counter;

#[unsafe(no_mangle)]
pub unsafe fn android_main(app: AndroidApp) {
    craft_set_android_app(app);
    main();
}
