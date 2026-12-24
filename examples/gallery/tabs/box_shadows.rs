use retgui::elements::Container;
use retgui::style::BoxShadow;
use retgui::{Color, Role, px, rgba};
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct BoxShadowsDemo;

impl Component<Container> for BoxShadowsDemo {
    type Message = ();

    fn view(&self) -> Container {
        let dropshadow_box = Container::new()
            .accessibility_role(Role::Image)
            .accessibility_label("Red rounded rectangle with two soft drop shadows and a light inset shadow")
            .box_shadows(vec![
                BoxShadow::new(false, 0.0, 2.0, 4.0, 0.0, rgba(0, 0, 0, 64)),
                BoxShadow::new(false, 0.0, 8.0, 16.0, 0.0, rgba(0, 0, 0, 76)),
                BoxShadow::new(true, 0.0, 3.0, 6.0, 0.0, rgba(255, 255, 255, 100)),
            ])
            .border_radius_all((8.0, 8.0))
            .padding(px(15), px(30), px(15), px(30))
            .background_color(Color::from_rgb8(255, 0, 0));

        Container::new().push(title("Box Shadows")).push(dropshadow_box)
    }

    fn update(&mut self, _: ()) {}
}
