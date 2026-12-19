use retgui::elements::{Button, Container, Text, Window};
use retgui::events::Event;
use retgui::style::{AlignItems, FlexDirection, JustifyContent};
use retgui::theme::{ColorRole, MaterialTheme, TypographyRole};
use retgui::{RetGuiOptions, pct, px, retgui_main};

use retgui_builder::{Component, ElementBuilder, TextBuilder};

struct Counter {
    count: i64,
    count_text: Text,
}

impl Counter {
    fn new() -> Self {
        Self {
            count: 0,
            count_text: Text::new("Count: 0").typography_role(TypographyRole::HeadlineMedium),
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
                .background_role(background)
                .on_click(move |event| {
                    event.stop_propagation();
                    message
                })
                .push(Text::new(label).selectable(false))
        };

        Container::new()
            .width(pct(100))
            .height(pct(100))
            .flex_direction(FlexDirection::Column)
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .row_gap(px(12))
            .push(&self.count_text)
            .push(
                Container::new()
                    .column_gap(px(8))
                    .push(create_button(
                        "Decrement",
                        ColorRole::SecondaryContainer,
                        CounterMessage::Decrement,
                    ))
                    .push(create_button(
                        "Increment",
                        ColorRole::Primary,
                        CounterMessage::Increment,
                    )),
            )
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            CounterMessage::Increment => self.count += 1,
            CounterMessage::Decrement => self.count -= 1,
        }
        self.count_text.set_text(&format!("Count: {}", self.count));
    }
}

pub fn main() {
    MaterialTheme::follow_system(MaterialTheme::light(), MaterialTheme::dark());
    Window::new("Counter").push(Counter::new());
    retgui_main(RetGuiOptions::basic("Counter"));
}
