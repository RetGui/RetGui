use retgui::elements::{Button, Container, Text, Window};
use retgui::px;
use retgui::style::FontWeight;
use retgui::theme::ColorRole;
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct MultipleWindowsDemo;

pub(super) struct OpenWindow;

impl Component<Container> for MultipleWindowsDemo {
    type Message = OpenWindow;

    fn view(&self) -> Container {
        let open = Button::new()
            .push(Text::new("Open a new window"))
            .padding(px(5.0), px(15.0), px(5.0), px(15.0))
            .border_radius_all((1.0, 1.0))
            .border_role(ColorRole::Outline)
            .border_width_all(px(1.0))
            .on_click(|_| OpenWindow);

        Container::new().push(title("Multiple Windows")).push(open)
    }

    fn update(&mut self, _: OpenWindow) {
        Window::new("A new window!").push(Text::new("Hi!").font_size(32.0).font_weight(FontWeight::BOLD));
    }
}
