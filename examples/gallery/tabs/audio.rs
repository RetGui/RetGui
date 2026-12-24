use std::path::Path;

use retgui::elements::Audio;
use retgui_builder::{Component, ElementBuilder};

pub(super) struct AudioDemo;

impl Component<Audio> for AudioDemo {
    type Message = ();

    fn view(&self) -> Audio {
        #[cfg(target_arch = "wasm32")]
        let path = "examples/gallery/assets/1-11. Mice on Venus.mp3";
        #[cfg(not(target_arch = "wasm32"))]
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/1-11. Mice on Venus.mp3");
        Audio::new(Path::new(path)).accessibility_label("Mice on Venus audio player")
    }

    fn update(&mut self, _: ()) {}
}
