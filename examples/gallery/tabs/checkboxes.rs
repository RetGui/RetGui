use retgui::elements::{Checkbox, CheckboxGroup, Container, Text};
use retgui::style::FlexDirection;
use retgui::{fit_content, px};
use retgui_builder::{Component, ElementBuilder, TextBuilder};

use super::title;

pub(super) struct CheckboxesDemo;

impl Component<Container> for CheckboxesDemo {
    type Message = (String, bool);

    fn view(&self) -> Container {
        Container::column().push(title("Checkbox")).push(
            CheckboxGroup::new("Select your favorite foods")
                .width(fit_content())
                .on_checkbox_toggled(|event| (event.label.clone(), event.status))
                .flex_direction(FlexDirection::Column)
                .gap(px(15.0), px(15.0))
                .push(Checkbox::new("coffee", true).push(Text::new("Coffee").selectable(false)))
                .push(Checkbox::new("tea", false).push(Text::new("Tea").selectable(false)))
                .push(Checkbox::new("红烧肉", false).push(Text::new("红烧肉").selectable(false)))
                .push(Checkbox::new("カツカレー", false).push(Text::new("カツカレー").selectable(false))),
        )
    }

    fn update(&mut self, (label, status): Self::Message) {
        println!("checkbox toggled: {label} - {status}");
    }
}
