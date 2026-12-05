use retgui::elements::{Button, Checkbox, Container, Element, Text, Window};
use retgui::style::{AlignItems, Display, FlexDirection, FontWeight, JustifyContent};
use retgui::{Color, RetGuiOptions, pct, px, retgui_main, rgb};
use retgui_builder::{Component, ElementBuilder, IntoElement};

use util::setup_logging;

struct CounterState {
    count: i32,
    counter_display: Text,
}

enum CounterMessage {
    Increment,
    Decrement,
}

impl CounterState {
    fn new() -> Self {
        Self {
            count: 0,
            counter_display: Text::new("Count: 0"),
        }
    }
}

impl Component<Container> for CounterState {
    type Message = CounterMessage;

    fn view(&self) -> Container {
        let controls = Container::new()
            .column_gap(px(10))
            .push(
                Button::new()
                    .padding(px(8), px(18), px(8), px(18))
                    .border_radius_all((6.0, 6.0))
                    .background_color(rgb(71, 85, 105))
                    .push(Text::new("-1").color(Color::WHITE).set_selectable(false))
                    .on_click(|_| Self::Message::Decrement),
            )
            .push(
                Button::new()
                    .padding(px(8), px(18), px(8), px(18))
                    .border_radius_all((6.0, 6.0))
                    .background_color(rgb(29, 78, 216))
                    .push(Text::new("+1").color(Color::WHITE).set_selectable(false))
                    .on_click(|_| Self::Message::Increment),
            );

        Container::new()
            .flex_direction(FlexDirection::Column)
            .align_items(AlignItems::Center)
            .row_gap(px(16))
            .push(
                self.counter_display
                    .clone()
                    .font_size(32.0)
                    .font_weight(FontWeight::BOLD)
                    .color(rgb(30, 41, 59)),
            )
            .push(controls)
    }

    fn update(&mut self, message: Self::Message) {
        let count = match message {
            Self::Message::Increment => self.count + 1,
            Self::Message::Decrement => self.count - 1,
        };
        self.count = count;
        self.counter_display.clone().set_text(&format!("Count: {count}"));
    }
}

struct CounterVisibility {
    counter: Container,
}

enum VisibilityMessage {
    SetCounterVisible(bool),
}

impl Component<Checkbox> for CounterVisibility {
    type Message = VisibilityMessage;

    fn view(&self) -> Checkbox {
        Checkbox::new("Show counter", true)
            .push(Text::new("Show counter").set_selectable(false))
            .on_checkbox_toggled(|event| Self::Message::SetCounterVisible(event.status))
    }

    fn update(&mut self, message: Self::Message) {
        let Self::Message::SetCounterVisible(visible) = message;
        self.counter
            .set_display(if visible { Display::Flex } else { Display::None });
    }
}

pub fn counter() -> Container {
    let counter = CounterState::new().into_element();
    Container::new()
        .width(pct(100))
        .height(pct(100))
        .flex_direction(FlexDirection::Column)
        .align_items(AlignItems::Center)
        .justify_content(JustifyContent::Center)
        .row_gap(px(16))
        .push(CounterVisibility { counter: counter.clone() })
        .push(counter)
}

pub fn main() {
    setup_logging();

    Window::new("counter")
        .width(pct(100))
        .height(pct(100))
        .background_color(rgb(248, 250, 252))
        .push(counter());

    retgui_main(RetGuiOptions::basic("Counter"));
}
