use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use image::RgbaImage;
use js_sys::Promise;
use retgui_runtime::RetGuiRuntime;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlVideoElement};

use super::Playback;

pub(super) struct Player {
    video: HtmlVideoElement,
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    last_frame: Option<f64>,
    play_error: Rc<RefCell<Option<String>>>,
    request: Rc<Cell<u64>>,
}

impl Player {
    pub fn open(path: &Path) -> Result<Self, String> {
        let url = path.to_str().ok_or("Video URL must be valid UTF-8")?;
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or("No browser document")?;
        let video: HtmlVideoElement = document.create_element("video").map_err(message)?.unchecked_into();
        let canvas: HtmlCanvasElement = document.create_element("canvas").map_err(message)?.unchecked_into();
        let context = canvas
            .get_context("2d")
            .map_err(message)?
            .ok_or("Cannot create a canvas context")?
            .unchecked_into();
        video.set_cross_origin(Some("anonymous"));
        video.set_preload("auto");
        video.set_attribute("playsinline", "").map_err(message)?;
        video.set_src(url);
        Ok(Self {
            video,
            canvas,
            context,
            last_frame: None,
            play_error: Rc::default(),
            request: Rc::default(),
        })
    }

    pub fn play(&self, playing: bool) {
        self.play_error.borrow_mut().take();
        let request_id = self.request.get().wrapping_add(1);
        self.request.set(request_id);
        if playing {
            if self.video.ended() {
                self.video.set_current_time(0.0);
            }
            match self.video.play() {
                Ok(promise) => {
                    let error = Rc::downgrade(&self.play_error);
                    let request = Rc::downgrade(&self.request);
                    RetGuiRuntime::spawn_local(async move {
                        if let Err(reason) = JsFuture::from(promise).await
                            && request.upgrade().is_some_and(|request| request.get() == request_id)
                            && let Some(error) = error.upgrade()
                        {
                            *error.borrow_mut() = Some(message(reason));
                        }
                    });
                }
                Err(error) => *self.play_error.borrow_mut() = Some(message(error)),
            }
        } else {
            let _ = self.video.pause();
        }
    }

    pub fn seek(&self, seconds: f64) {
        self.video.set_current_time(seconds);
    }

    pub fn set_rate(&self, rate: f64, _position: f64) -> bool {
        self.video.set_playback_rate(rate);
        true
    }

    pub fn volume(&self, volume: f64) {
        self.video.set_volume(volume);
    }

    pub fn poll(&mut self) -> Result<Playback, String> {
        if let Some(error) = self.video.error() {
            return Err(error.message());
        }
        if let Some(error) = self.play_error.borrow_mut().take() {
            return Err(error);
        }
        let position = self.video.current_time();
        let playing = !self.video.paused() && !self.video.ended();
        let seeking = self.video.seeking();
        let duration = self.video.duration();
        let mut state = Playback {
            position,
            duration,
            playing,
            pending: self.video.ready_state() < 2 || seeking,
            ..Playback::default()
        };
        let (source_width, source_height) = (self.video.video_width(), self.video.video_height());
        if !state.pending && source_width > 0 && source_height > 0 && self.last_frame != Some(position) {
            let scale = (1920.0 / f64::from(source_width.max(source_height))).min(1.0);
            let width = (f64::from(source_width) * scale).round().max(1.0) as u32;
            let height = (f64::from(source_height) * scale).round().max(1.0) as u32;
            if self.canvas.width() != width || self.canvas.height() != height {
                self.canvas.set_width(width);
                self.canvas.set_height(height);
            }
            self.context
                .draw_image_with_html_video_element_and_dw_and_dh(
                    &self.video,
                    0.0,
                    0.0,
                    f64::from(width),
                    f64::from(height),
                )
                .map_err(message)?;
            let pixels = self
                .context
                .get_image_data(0.0, 0.0, f64::from(width), f64::from(height))
                .map_err(message)?;
            state.frame = RgbaImage::from_raw(width, height, pixels.data().0);
            self.last_frame = Some(position);
        }
        Ok(state)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.video.pause();
        let _ = self.video.remove_attribute("src");
        self.video.load();
    }
}

pub(super) async fn sleep(duration: Duration) {
    let milliseconds = duration.as_millis().max(1) as i32;
    let timer = Promise::new(&mut |resolve, _reject| {
        if let Some(window) = web_sys::window()
            && window
                .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds)
                .is_ok()
        {
            return;
        }
        let _ = resolve.call0(&JsValue::UNDEFINED);
    });
    let _ = JsFuture::from(timer).await;
}

fn message(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
