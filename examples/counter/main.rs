use craft::elements::{Button, Container, Text, Window};
use craft::events::Event;
use craft::style::{AlignItems, JustifyContent};
use craft::theme::{ColorRole, MaterialTheme, TypographyRole};
use craft::{CraftOptions, pct, px, craft_main};

use craft_builder::{Component, ElementBuilder, TextBuilder};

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

        Container::column()
            .width(pct(100))
            .height(pct(100))
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .row_gap(px(12))
            .push(&self.count_text)
            .push(
                Container::row()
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
    craft_main(CraftOptions::basic("Counter"));
}
