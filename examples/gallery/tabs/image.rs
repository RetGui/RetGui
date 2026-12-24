use retgui::elements::{Container, Image};
use retgui::{ResourceId, px};
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct ImageDemo;

impl Component<Container> for ImageDemo {
    type Message = ();

    fn view(&self) -> Container {
        let image = Image::new(ResourceId::StaticBytes(include_bytes!("../assets/fjord.jpg")))
            .accessibility_label(
                "A deep blue fjord winds between steep cliffs. Hikers gather on a rocky ledge in the foreground.",
            )
            .width(px(300.0))
            .height(px(200.0));

        Container::new().push(title("Image")).push(image)
    }

    fn update(&mut self, _: ()) {}
}
