use std::cell::RefCell;
use std::rc::Rc;

use retgui::elements::{Container, Element, Image, Radio, RadioGroup, Text};
use retgui::style::{Display, FlexDirection, JustifyContent};
use retgui::theme::ColorRole;
use retgui::{ResourceId, fit_content, pct, px, rgba};
use retgui_builder::{Component, ElementBuilder, ImageBuilder, RadioBuilder};

use super::title;

pub(super) struct RadioButtonsDemo {
    green: Image,
}

impl Component<Container> for RadioButtonsDemo {
    type Message = bool;

    fn view(&self) -> Container {
        let active_color = Rc::new(RefCell::new("red".to_string()));

        Container::column().push(title("Radio Button")).push(
            RadioGroup::new("Pick a color")
                .width(fit_content())
                .max_width(pct(100))
                .display(Display::Flex)
                .flex_direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .push(Radio::new("red", "red", active_color.clone()).push(Text::new("red")))
                .push(
                    Radio::new("green", "green", active_color.clone())
                        .push(&self.green)
                        .hide_radio(),
                )
                .push(Radio::new("blue", "blue", active_color).push(Text::new("blue")))
                .on_radio_value_changed(|event| event.value.borrow().as_str() == "green"),
        )
    }

    fn update(&mut self, green_selected: bool) {
        if green_selected {
            self.green.set_border_role(ColorRole::Primary);
        } else {
            self.green.set_border_color_all(rgba(0, 0, 0, 0));
        }
    }
}

impl RadioButtonsDemo {
    pub(super) fn new() -> Self {
        let green = Image::new(ResourceId::Url(
            "https://www.iconsdb.com/icons/preview/green/square-xxl.png".to_string(),
        ))
        .decorative(true)
        .border_width_all(px(1))
        .border_color_all(rgba(0, 0, 0, 0));
        Self { green }
    }
}
