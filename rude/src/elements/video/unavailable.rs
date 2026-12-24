use std::path::Path;

use super::Playback;

pub(super) struct Player;

impl Player {
    pub fn open(_path: &Path) -> Result<Self, String> {
        Err("Video playback is unavailable in this build".to_owned())
    }

    pub fn play(&self, _playing: bool) {}

    pub fn seek(&self, _seconds: f64) {}

    pub fn volume(&self, _volume: f64) {}

    pub fn set_rate(&self, _rate: f64, _position: f64) -> bool {
        false
    }

    pub fn poll(&mut self) -> Result<Playback, String> {
        Ok(Playback::default())
    }
}
