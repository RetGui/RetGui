use retgui::elements::{Button, Container, Element, Text, TextArea, TextInput};
use retgui::style::Overflow;
use retgui::theme::ColorRole;
use retgui::{Role, px};
use retgui_builder::{Component, ElementBuilder, TextBuilder};

use super::title;

pub(super) struct TextInputDemo {
    text_area: TextArea,
    submitted_text: Text,
}

pub(super) enum TextInputMessage {
    SetText,
    Submitted(String),
}

impl TextInputDemo {
    pub(super) fn new() -> Self {
        Self {
            text_area: TextArea::new("An element for text input")
                .width(px(200.0))
                .height(px(200.0)),
            submitted_text: Text::new("Press Enter to show the text here.").accessibility_role(Role::Status),
        }
    }
}

impl Component<Container> for TextInputDemo {
    type Message = TextInputMessage;

    fn view(&self) -> Container {
        let editable = Text::new("Editable text").margin_vertical(px(6.0));
        let single_line = Text::new("TextInput (single line)").margin_vertical(px(6.0));
        let multiline = Text::new("TextArea (multiline)").margin_vertical(px(6.0));
        let sample = "First line\nSecond line\nThird line";
        self.text_area.set_accessibility_labelled_by(&editable);

        Container::new()
            .push(title("Text Input"))
            .push(editable)
            .push(&self.text_area)
            .push(
                Button::new()
                    .padding(px(5.0), px(15.0), px(5.0), px(15.0))
                    .border_radius_all((4.0, 4.0))
                    .background_role(ColorRole::Primary)
                    .push(Text::new("set_text").selectable(false))
                    .on_click(|_| TextInputMessage::SetText),
            )
            .push(&single_line)
            .push(
                TextInput::new(sample)
                    .accessibility_labelled_by(&single_line)
                    .width(px(200.0))
                    .on_text_input_submitted(|event| TextInputMessage::Submitted(event.value.clone())),
            )
            .push(&self.submitted_text)
            .push(&multiline)
            .push(
                TextArea::new(sample)
                    .accessibility_labelled_by(&multiline)
                    .width(px(200.0))
                    .height(px(96.0))
                    .overflow_y(Overflow::Scroll),
            )
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            TextInputMessage::SetText => self.text_area.set_text("foo"),
            TextInputMessage::Submitted(value) => self.submitted_text.set_text(&value),
        }
    }
}
