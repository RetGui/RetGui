use std::cell::RefCell;
use std::path::Path;
use std::rc::Weak;

use super::{AudioInner, PlaybackTimes};

pub(super) struct Player;

impl Player {
    pub fn open(_path: &Path, _owner: Weak<RefCell<AudioInner>>) -> Option<Self> {
        None
    }

    pub fn is_playing(&self) -> bool {
        false
    }

    pub fn play(&mut self) {}

    pub fn pause(&mut self) {}

    pub fn seek(&mut self, _seconds: f64) {}

    pub fn set_volume(&mut self, _volume: f64) {}

    pub fn times(&self) -> Option<PlaybackTimes> {
        None
    }
}
