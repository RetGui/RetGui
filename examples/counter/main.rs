use retgui::elements::{Button, Container, Text, Window};
use retgui::events::Event;
use retgui::style::{AlignItems, FlexDirection, JustifyContent};
use retgui::{RetGuiOptions, pct, px, retgui_main, rgb};

use retgui_builder::{Component, ElementBuilder, TextBuilder};

struct Counter {
    count: i64,
    count_text: Text,
}

impl Counter {
    fn new() -> Self {
        Self {
            count: 0,
            count_text: Text::new("Count: 0"),
        }
    }
}

#[derive(Clone, Copy)]
enum CounterMessage {
    Increment,
    Decrement,
}

impl Component<Container> for Counter {
    type Message = CounterMessage;

    fn view(&self) -> Container {
        let create_button = |label: &str, background, message: CounterMessage| {
            Button::new()
                .padding_all(px(6))
                .background_color(background)
                .on_click(move |event| {
                    event.stop_propagation();
                    message
                })
                .push(Text::new(label).color(rgb(32, 41, 46)).selectable(false))
        };

        Container::new()
            .width(pct(100))
            .height(pct(100))
            .flex_direction(FlexDirection::Column)
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .row_gap(px(12))
            .push(self.count_text.clone())
            .push(
                Container::new()
                    .column_gap(px(8))
                    .push(create_button(
                        "Decrement",
                        rgb(255, 226, 216),
                        CounterMessage::Decrement,
                    ))
                    .push(create_button(
                        "Increment",
                        rgb(212, 241, 229),
                        CounterMessage::Increment,
                    )),
            )
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            CounterMessage::Increment => self.count += 1,
            CounterMessage::Decrement => self.count -= 1,
        }
        self.count_text.clone().set_text(&format!("Count: {}", self.count));
    }
}

pub fn main() {
    Window::new("Counter").push(Counter::new());
    retgui_main(RetGuiOptions::basic("Counter"));
}
