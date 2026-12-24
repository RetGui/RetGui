use retgui::elements::{Container, Dropdown, DropdownItem, Text};
use retgui::px;
use retgui_builder::{Component, DropdownBuilder, ElementBuilder};

use super::title;

pub(super) struct DropdownDemo;

impl Component<Container> for DropdownDemo {
    type Message = ();

    fn view(&self) -> Container {
        let dropdown = Dropdown::new()
            .accessibility_label("Pet")
            .width(px(100.0))
            .push(DropdownItem::new(Text::new("Cat")))
            .push(DropdownItem::new(Text::new("Dog")))
            .selected_item(0);

        Container::new()
            .min_width(px(200.0))
            .push(title("Dropdown"))
            .push(dropdown)
    }

    fn update(&mut self, _: ()) {}
}
