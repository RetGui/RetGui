use retgui::elements::{Container, TinyVg};
use retgui::{ResourceId, px};
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct TinyVgDemo;

impl Component<Container> for TinyVgDemo {
    type Message = ();

    fn view(&self) -> Container {
        let tinyvg = TinyVg::new(ResourceId::StaticBytes(include_bytes!("../tiger.tvg")))
            .accessibility_label("An orange and black tiger with bright green eyes bares its long fangs.")
            .width(px(250.0))
            .height(px(250.0));

        Container::new().push(title("TinyVG")).push(tinyvg)
    }

    fn update(&mut self, _: ()) {}
}
