use std::cell::RefCell;
use std::path::Path;
use std::rc::Weak;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::JsFuture;

use web_sys::HtmlAudioElement;

use retgui_runtime::RetGuiRuntime;

use super::{AudioInner, PlaybackTimes};

const EVENTS: &[&str] = &[
    "loadedmetadata",
    "durationchange",
    "timeupdate",
    "seeked",
    "play",
    "pause",
    "ended",
    "error",
];

pub(super) struct Player {
    audio: HtmlAudioElement,
    owner: Weak<RefCell<AudioInner>>,
    listener: Closure<dyn FnMut()>,
}

impl Player {
    pub fn open(path: &Path, owner: Weak<RefCell<AudioInner>>) -> Option<Self> {
        let url = path.to_str()?;
        let audio = HtmlAudioElement::new().ok()?;
        let target = owner.clone();
        let listener = Closure::new(move || {
            if let Some(target) = target.upgrade() {
                target.borrow().update();
            }
        });
        let player = Self {
            audio,
            owner,
            listener,
        };
        for event in EVENTS {
            player
                .audio
                .add_event_listener_with_callback(event, player.listener.as_ref().unchecked_ref())
                .ok()?;
        }
        player.audio.set_preload("metadata");
        player.audio.set_src(url);
        Some(player)
    }

    pub fn is_playing(&self) -> bool {
        !self.audio.paused() && !self.audio.ended() && self.audio.error().is_none()
    }

    pub fn play(&mut self) {
        if self.audio.ended() {
            self.audio.set_current_time(0.0);
        }
        // Call play during the user gesture. Only the promise handling can be deferred.
        let promise = self.audio.play();
        let owner = self.owner.clone();
        RetGuiRuntime::spawn_local(async move {
            let result = match promise {
                Ok(promise) => JsFuture::from(promise).await,
                Err(error) => Err(error),
            };
            // A pause or a newer play can supersede this request. Read the live state.
            if let Err(error) = result
                && let Some(owner) = owner.upgrade()
            {
                retgui_logging::debug!("Audio playback did not start: {error:?}");
                owner.borrow().update();
            }
        });
    }

    pub fn pause(&mut self) {
        let _ = self.audio.pause();
    }

    pub fn seek(&mut self, seconds: f64) {
        self.audio.set_current_time(seconds);
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.audio.set_volume(volume);
    }

    pub fn times(&self) -> Option<PlaybackTimes> {
        self.audio.error().is_none().then(|| PlaybackTimes {
            position: self.audio.current_time(),
            duration: self.audio.duration(),
        })
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        for event in EVENTS {
            let _ = self
                .audio
                .remove_event_listener_with_callback(event, self.listener.as_ref().unchecked_ref());
        }
        let _ = self.audio.pause();
        let _ = self.audio.remove_attribute("src");
        self.audio.load();
    }
}
