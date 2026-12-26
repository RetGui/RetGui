//! Audio playback with Craft controls.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::Arc;

use craft_primitives::brush::Brush;
use craft_renderer::RenderList;
use craft_resource_manager::{ResourceId, ResourceManager};

use crate::elements::element_data::ElementData;
use crate::elements::internal_helpers::{apply_generic_container_layout, draw_generic_container, push_child_to_element};
use crate::elements::traits::clone_element;
use crate::elements::{AsElement, Button, DynElement, Element, ElementInternals, Slider, Text, TinyVg, scrollable};
use crate::events::EventKind;
use crate::layout::GummyTree;
use crate::style::{AlignItems, Display, Unit};
use crate::text::text_context::TextContext;
use crate::{Color, fit_content, pct, rgb};

cfg_select! {
    any(not(feature = "audio"), target_os = "android", target_os = "ios") => {
        mod unavailable;
        use unavailable::Player;
    }
    target_arch = "wasm32" => {
        mod web;
        use web::Player;
    }
    _ => {
        mod native;
        use native::Player;
    }
}

// StaticBytes resource IDs compare by address. Keep a single instance of each icon.
static PLAY: ResourceId = ResourceId::StaticBytes(include_bytes!("../../assets/play.tvg"));
static PAUSE: ResourceId = ResourceId::StaticBytes(include_bytes!("../../assets/pause.tvg"));
const VOLUME: ResourceId = ResourceId::StaticBytes(include_bytes!("../../assets/volume.tvg"));

/// Plays an audio file.
#[derive(Clone)]
pub struct Audio {
    pub(crate) inner: Rc<RefCell<AudioInner>>,
}

/// Holds a non-owning reference to an [`Audio`] element.
#[derive(Clone, Debug)]
pub struct WeakAudio {
    inner: Weak<RefCell<AudioInner>>,
}

impl WeakAudio {
    /// Attempts to upgrade to an [`Audio`] element.
    ///
    /// Returns `None` if the element has already been dropped.
    pub fn upgrade(&self) -> Option<Audio> {
        self.inner.upgrade().map(|inner| Audio { inner })
    }
}

pub(crate) struct AudioInner {
    element_data: ElementData,
    path: PathBuf,
    player: Option<Player>,
    play_button: Button,
    play_button_icon: TinyVg,
    track: Slider,
    volume_track: Slider,
    duration: Text,
}

#[derive(Clone, Copy, Default)]
struct PlaybackTimes {
    position: f64,
    duration: f64,
}

impl Element for Audio {}

impl Drop for AudioInner {
    fn drop(&mut self) {
        ElementInternals::drop(self)
    }
}

impl AsElement for Audio {
    fn with<R>(&self, callback: impl FnOnce(&dyn ElementInternals) -> R) -> R {
        callback(&*self.inner.borrow())
    }

    fn with_mut<R>(&self, callback: impl FnOnce(&mut dyn ElementInternals) -> R) -> R {
        callback(&mut *self.inner.borrow_mut())
    }
}

impl crate::elements::ElementData for AudioInner {
    fn element_data(&self) -> &ElementData {
        &self.element_data
    }

    fn element_data_mut(&mut self) -> &mut ElementData {
        &mut self.element_data
    }
}

impl ElementInternals for AudioInner {
    fn deep_clone(&self) -> DynElement {
        let inner = clone_element(self, |_, _| None);
        {
            let mut audio = inner.borrow_mut();
            audio.attach(&Rc::downgrade(&inner));
            let controls = audio.element_data.children.len();
            for child in self.element_data.children.iter().skip(controls) {
                audio.push(child.borrow().deep_clone());
            }
        }
        DynElement::new(inner)
    }

    fn apply_layout(
        &mut self,
        gummy_tree: &mut GummyTree,
        z_index: &mut u32,
        _text_context: &mut TextContext,
        scale_factor: f64,
    ) {
        apply_generic_container_layout(self, gummy_tree, z_index, scale_factor);
    }

    fn draw(
        &mut self,
        render_list: &mut RenderList,
        resource_manager: Arc<ResourceManager>,
        scale_factor: f64,
        text_context: &mut TextContext,
    ) {
        draw_generic_container(self, render_list, resource_manager, text_context, scale_factor);
    }

    fn on_event(&mut self, event: &mut EventKind, _text_context: &mut TextContext) {
        scrollable::handle_scroll_logic(self, event);
    }

    fn push(&mut self, child: DynElement) {
        push_child_to_element(self, child.inner);
    }
}

impl Audio {
    /// Creates a new [`WeakAudio`] reference to this element.
    pub fn downgrade(&self) -> WeakAudio {
        WeakAudio {
            inner: Rc::downgrade(&self.inner),
        }
    }

    /// On desktop, `path` names a local file. On the web it is a URL relative to the
    /// page or an absolute URL. Start playback from a user gesture such as a click.
    pub fn new(path: &Path) -> Self {
        Self {
            inner: AudioInner::new(path),
        }
    }

    pub fn set_controls(&self, controls: bool) {
        self.set_display(if controls { Display::Flex } else { Display::None });
    }

    pub fn play(self) -> Self {
        self.inner.borrow_mut().play();
        self
    }

    pub fn pause(self) -> Self {
        self.inner.borrow_mut().pause();
        self
    }

    pub fn toggle(self) -> Self {
        self.inner.borrow_mut().toggle();
        self
    }

    pub fn is_playing(&self) -> bool {
        self.inner.borrow().is_playing()
    }
}

impl Clone for AudioInner {
    fn clone(&self) -> Self {
        // deep_clone rebuilds the controls with callbacks bound to the new player.
        let mut data = self.element_data.clone();
        data.children.clear();
        let audio = Self::with_element_data(data, &self.path);
        audio.volume_track.set_value(self.volume_track.get_value());
        audio
    }
}

impl AudioInner {
    fn new(path: &Path) -> Rc<RefCell<Self>> {
        let inner = Rc::new_cyclic(|me: &Weak<RefCell<Self>>| {
            RefCell::new(Self::with_element_data(ElementData::new(me.clone(), true), path))
        });
        {
            let mut audio = inner.borrow_mut();
            audio.set_width(fit_content());
            audio.set_max_width(pct(100));
            audio.set_height(Unit::Px(24.0));
            audio.set_align_items(AlignItems::Center);
            audio.set_background_brush(Brush::Color(rgb(72, 72, 72)));
            audio.set_padding_all(Unit::Px(6.0));
            audio.set_column_gap(Unit::Px(12.0));
            audio.element_data.create_layout_node(None);
            audio.element_data.set_accessibility_role(issho::Role::Group);
            audio.element_data.set_accessibility_label("Audio player");
            audio.attach(&Rc::downgrade(&inner));
        }
        inner
    }

    fn with_element_data(element_data: ElementData, path: &Path) -> Self {
        let play_button = Button::new();
        play_button.set_accessibility_label("Play");
        let play_button_icon = TinyVg::new(PLAY.clone());
        play_button_icon.set_decorative(true);
        play_button_icon.set_color(Color::WHITE);
        play_button_icon.set_width(Unit::Px(16.0));
        play_button_icon.set_height(Unit::Px(16.0));
        let track = Slider::new(16.0);
        track.set_width(Unit::Px(200.0));
        track.set_thumb_color(Brush::Color(Color::WHITE));
        track.set_step(0.1);
        track.set_accessibility_label("Audio time scrubber");
        track.set_accessibility_value_text_formatter(super::slider::seek_value_text);
        track.set_media_duration(0.0);
        let volume_track = Slider::new(16.0);
        volume_track.set_thumb_color(Brush::Color(Color::WHITE));
        volume_track.set_accessibility_label("Volume");
        volume_track.set_value(100.0);
        let duration = Text::new("");
        duration.set_flex_shrink(0.0);
        duration.set_line_height(0.5);
        duration.set_color(Color::WHITE);
        duration.set_selectable(false);
        Self {
            element_data,
            path: path.to_owned(),
            player: None,
            play_button,
            play_button_icon,
            track,
            volume_track,
            duration,
        }
    }

    fn attach(&mut self, owner: &Weak<RefCell<AudioInner>>) {
        let audio = owner.clone();
        self.play_button.push_child(&self.play_button_icon);
        self.play_button.add_click_listener(move |_| {
            if let Some(audio) = audio.upgrade() {
                audio.borrow_mut().toggle();
            }
        });
        let audio = owner.clone();
        self.track.add_slider_value_changed_listener(move |event| {
            if let Some(audio) = audio.upgrade() {
                audio.borrow_mut().seek(event.value);
            }
        });
        let audio = owner.clone();
        self.volume_track.add_slider_value_changed_listener(move |event| {
            if let Some(audio) = audio.upgrade() {
                audio.borrow_mut().set_volume(event.value);
            }
        });
        self.push(self.play_button.as_dyn_element());
        self.push(self.track.as_dyn_element());
        self.push(self.duration.as_dyn_element());
        let volume_icon = TinyVg::new(VOLUME);
        volume_icon.set_decorative(true);
        volume_icon.set_color(Color::WHITE);
        volume_icon.set_width(Unit::Px(16.0));
        volume_icon.set_height(Unit::Px(16.0));
        self.push(volume_icon.as_dyn_element());
        self.push(self.volume_track.as_dyn_element());
        self.player = Player::open(&self.path, owner.clone());
        self.set_volume(self.volume_track.get_value());
        self.update();
    }

    fn toggle(&mut self) {
        if self.is_playing() {
            self.pause();
        } else {
            self.play();
        }
    }

    fn is_playing(&self) -> bool {
        self.player.as_ref().is_some_and(Player::is_playing)
    }

    fn play(&mut self) {
        if let Some(player) = &mut self.player
            && !player.is_playing()
        {
            player.play();
            self.update();
        }
    }

    fn pause(&mut self) {
        if let Some(player) = &mut self.player {
            player.pause();
            self.update();
        }
    }

    fn seek(&mut self, seconds: f64) {
        if let Some(player) = &mut self.player
            && seconds.is_finite()
            && self.track.get_max() > 0.0
        {
            player.seek(seconds.clamp(0.0, self.track.get_max()));
            self.update();
        }
    }

    fn set_volume(&mut self, percent: f64) {
        if let Some(player) = &mut self.player
            && percent.is_finite()
        {
            player.set_volume((percent / 100.0).clamp(0.0, 1.0));
        }
    }

    fn update(&self) -> bool {
        let playing = self.is_playing();
        let icon = if playing { &PAUSE } else { &PLAY };
        if &self.play_button_icon.get_resource_id() != icon {
            self.play_button
                .set_accessibility_label(if playing { "Pause" } else { "Play" });
            self.play_button_icon.set_resource_id(icon.clone());
        }
        let times = self.player.as_ref().and_then(Player::times);
        let PlaybackTimes { position, duration } = times.unwrap_or_default();
        // Browser duration is NaN before metadata arrives and can be infinite for streams.
        let duration = finite_time(duration);
        let position = finite_time(position);
        if self.track.get_max() != duration {
            self.track.set_media_duration(duration);
        }
        self.track.set_playback_position(position);
        let label = if times.is_some() {
            format_time(position as u32, duration as u32)
        } else {
            "Audio unavailable".to_owned()
        };
        if self.duration.text() != label {
            self.duration.set_accessibility_hidden(times.is_some());
            self.duration.set_text(&label);
        }
        self.request_window_redraw();
        playing
    }
}

fn finite_time(time: f64) -> f64 {
    if time.is_finite() { time.max(0.0) } else { 0.0 }
}

fn format_time(current_time: u32, total_time: u32) -> String {
    let current_hours = current_time / 3600;
    let current_minutes = (current_time % 3600) / 60;
    let current_seconds = current_time % 60;

    let total_hours = total_time / 3600;
    let total_minutes = (total_time % 3600) / 60;
    let total_seconds = total_time % 60;

    if total_hours > 0 {
        format!(
            "{:02}:{:02}:{:02}/{:02}:{:02}:{:02}",
            current_hours, current_minutes, current_seconds, total_hours, total_minutes, total_seconds
        )
    } else {
        format!(
            "{:02}:{:02}/{:02}:{:02}",
            current_minutes, current_seconds, total_minutes, total_seconds
        )
    }
}
