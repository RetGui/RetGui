use retgui::elements::{Button, Container, Element, Text};
use retgui::style::Overflow;
use retgui::theme::ColorRole;
use retgui::{Role, px};
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct ScrollableDemo {
    scrollable: Container,
}

pub(super) struct ScrollToTop;

impl ScrollableDemo {
    pub(super) fn new() -> Self {
        let scrollable = Container::new()
            .accessibility_role(Role::Region)
            .accessibility_label("Scrollable text")
            .overflow_y(Overflow::Scroll)
            .width(px(200.0))
            .max_height(px(150.0))
            .padding(px(5.0), px(15.0), px(5.0), px(15.0))
            .border_radius_all((1.0, 1.0))
            .border_role(ColorRole::Outline)
            .border_width_all(px(1.0))
            .push(Text::new("The Start"))
            .push(Text::new("The Middle").margin(px(50.0), px(0.0), px(250.0), px(0.0)))
            .push(Text::new("The End").padding(px(0.0), px(0.0), px(10.0), px(0.0)));

        Self { scrollable }
    }
}

impl Component<Container> for ScrollableDemo {
    type Message = ScrollToTop;

    fn view(&self) -> Container {
        let button = Button::new()
            .background_role(ColorRole::Primary)
            .on_click(|_| ScrollToTop)
            .push(
                Text::new("Scroll to the top")
                    .font_size(14.0)
                    .padding(px(3.0), px(5.0), px(3.0), px(5.0)),
            );

        Container::new()
            .push(title("Scrollable"))
            .push(&self.scrollable)
            .push(button)
    }

    fn update(&mut self, _: Self::Message) {
        self.scrollable.set_scroll_to_top();
    }
}
