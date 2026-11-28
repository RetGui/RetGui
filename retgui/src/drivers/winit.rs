//! Integration with the winit event loop.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::task::{Wake, Waker};
#[cfg(not(target_arch = "wasm32"))]
use std::time;

use retgui_logging::info;
#[cfg(not(target_arch = "wasm32"))]
use retgui_runtime::RetGuiRuntime;

use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
#[cfg(not(target_arch = "wasm32"))]
use winit::event_loop::EventLoopProxy;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopBuilder};
#[cfg(target_os = "android")]
use winit::platform::android::EventLoopBuilderExtAndroid;
use winit::window::WindowId;

use crate::app::App;
use crate::drivers::Driver;

#[cfg(not(target_arch = "wasm32"))]
const WAIT_TIME: time::Duration = time::Duration::from_millis(10);

/// A winit driver.
pub struct WinitDriver {
    app: App,
    #[cfg(not(target_arch = "wasm32"))]
    local_task_wake: Option<Arc<LocalTaskWake>>,
}

#[cfg(not(target_arch = "wasm32"))]
struct LocalTaskWake {
    proxy: EventLoopProxy,
    pending: AtomicBool,
}

#[cfg(not(target_arch = "wasm32"))]
impl Wake for LocalTaskWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if !self.pending.swap(true, Ordering::AcqRel) {
            self.proxy.wake_up();
        }
    }
}

impl ApplicationHandler for WinitDriver {
    fn proxy_wake_up(&mut self, _event_loop: &dyn ActiveEventLoop) {
        self.app.on_render_ready();
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_ready_local_tasks();
    }

    fn new_events(&mut self, _event_loop: &dyn ActiveEventLoop, cause: StartCause) {
        self.app.wait_cancelled = matches!(cause, StartCause::WaitCancelled { .. })
    }

    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.app.on_resume(Some(event_loop));
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_ready_local_tasks();
    }

    fn window_event(&mut self, _event_loop: &dyn ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        let Some(window) = self.app.window_by_id(window_id) else {
            return;
        };
        self.app.on_window_event(window, event);
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        if event_loop.exiting() {
            return;
        }
        self.app.on_about_to_wait(Some(event_loop));
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_ready_local_tasks();
        self.maybe_exit(event_loop);

        #[cfg(not(target_arch = "wasm32"))]
        event_loop.set_control_flow(ControlFlow::WaitUntil(time::Instant::now() + WAIT_TIME));
        #[cfg(target_arch = "wasm32")]
        event_loop.set_control_flow(ControlFlow::Wait);
    }

    fn suspended(&mut self, _event_loop: &dyn ActiveEventLoop) {
        self.app.on_suspended();
    }
}

impl Driver for WinitDriver {
    fn new(app: App) -> Self {
        Self {
            app,
            #[cfg(not(target_arch = "wasm32"))]
            local_task_wake: None,
        }
    }

    fn run(self) {
        let mut event_loop_builder = EventLoopBuilder::default();

        #[cfg(target_os = "android")]
        {
            let app = crate::ANDROID_APP
                .take()
                .expect("retgui_set_android_app must be called.");
            event_loop_builder.with_android_app(app);
        }

        let event_loop = event_loop_builder.build().expect("Failed to create winit event loop.");
        info!("Created winit event loop.");
        #[cfg(not(target_arch = "wasm32"))]
        let result = {
            let wake = Arc::new(LocalTaskWake {
                proxy: event_loop.create_proxy(),
                pending: AtomicBool::new(true),
            });
            let waker = Waker::from(wake.clone());
            let driver = Self {
                local_task_wake: Some(wake),
                ..self
            };
            RetGuiRuntime::with_local_task_waker(waker, || event_loop.run_app(driver))
        };
        #[cfg(target_arch = "wasm32")]
        let result = event_loop.run_app(self);
        result.expect("run_app failed");
    }
}

impl WinitDriver {
    #[cfg(not(target_arch = "wasm32"))]
    fn poll_ready_local_tasks(&self) {
        if let Some(wake) = &self.local_task_wake
            && wake.pending.swap(false, Ordering::AcqRel)
        {
            self.app.runtime.poll_local_tasks();
        }
    }

    fn maybe_exit(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.app.close_requested() {
            info!("Exiting winit event loop");

            event_loop.exit();
        }
    }
}
