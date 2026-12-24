//! A retained GUI.

pub use image;
pub use issho::{LiveSetting, Role};

pub use rude_primitives::brush::Brush;
pub use rude_primitives::{
    Color, ColorStop, Extend, Gradient, GradientKind, HueDirection, LinearGradientData, NonNegativeF32,
    RadialGradientData, SweepGradientData, geometry, palette,
};

pub use rude_renderer::RendererType;

pub use rude_resource_manager::ResourceId;

pub use rude_runtime::{self, RudeRuntime};

pub use winit;

pub use crate::app::App;
pub use crate::options::RudeOptions;
pub use crate::utils::rude_error::RudeError;
pub use crate::utils::style_helpers::{auto, fit_content, max_content, min_content, pct, px, rgb, rgba};

#[cfg(target_os = "android")]
use std::cell::RefCell;

use rude_logging::info;

#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

use crate::drivers::Driver;
use crate::drivers::winit::WinitDriver;

pub mod drivers;
pub mod elements;
pub mod events;
pub mod layout;
pub mod style;
pub mod text;
pub mod theme;

mod accessibility;
mod app;
mod clipboard;
mod options;
mod perf_stats;
mod platform;
mod utils;
mod window_manager;
mod render_message;

#[cfg(target_os = "android")]
thread_local! {
    static ANDROID_APP: RefCell<Option<AndroidApp>> = const { RefCell::new(None) };
}

/// Starts the Rude application.
///
/// This will block the current thread until all [`Window`](elements::Window) instances have been closed.
/// On Android, [`rude_set_android_app`] must be called prior.
///
/// # Example
///
/// ```no_run
/// use rude::{rude_main, RudeOptions};
/// use rude::elements::Window;
///
/// fn main() {
///     Window::new("Rude");
///     rude_main(RudeOptions::default());
/// }
/// ```
pub fn rude_main(options: RudeOptions) {
    rude_main_with_driver::<WinitDriver>(options);
}

/// Starts the Rude application using a custom [`Driver`].
///
/// Rude initializes the [`App`], constructs `D` through [`Driver::new`], and
/// transfers ownership of the app to the driver. This is the advanced
/// counterpart to [`rude_main`]; most applications should use the default
/// winit driver.
///
/// # Example
///
/// ```no_run
/// use rude::drivers::Driver;
/// use rude::{App, RudeOptions, rude_main_with_driver};
///
/// struct PlatformDriver {
///     app: App,
/// }
///
/// impl Driver for PlatformDriver {
///     fn new(app: App) -> Self {
///         Self { app }
///     }
///
///     fn run(mut self) {
///         self.app.on_resume(None);
///         while !self.app.close_requested() {
///             self.app.on_about_to_wait(None);
///             // Wait for and forward native events here.
///             break;
///         }
///     }
/// }
///
/// rude_main_with_driver::<PlatformDriver>(RudeOptions::default());
/// ```
pub fn rude_main_with_driver<D>(options: RudeOptions)
where
    D: Driver,
{
    info!("Rude started");
    D::new(App::new(options)).run();
}

/// Sets the [`AndroidApp`] for rude to use.
#[cfg(target_os = "android")]
pub fn rude_set_android_app(app: AndroidApp) {
    ANDROID_APP.with_borrow_mut(|android_app| {
        *android_app = Some(app);
    })
}
