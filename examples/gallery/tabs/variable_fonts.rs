use retgui::elements::{Container, Element, Slider, Text};
use retgui::px;
use retgui::style::FontWeight;
use retgui_builder::{Component, ElementBuilder, SliderBuilder};

use super::title;

pub(super) struct VariableFontsDemo {
    preview: Text,
    weight_label: Text,
}

impl VariableFontsDemo {
    pub(super) fn new() -> Self {
        let preview = Text::new(
            "The quick brown fox jumps over the lazy dog.\nABCDEFGHIJKLMNOPQRSTUVWXYZ\nabcdefghijklmnopqrstuvwxyz 0123456789",
        )
        .font_family("Roboto")
        .font_size(36.0)
        .font_weight(FontWeight::NORMAL);

        Self {
            preview,
            weight_label: Text::new("Weight: 400"),
        }
    }
}

impl Component<Container> for VariableFontsDemo {
    type Message = FontWeight;

    fn view(&self) -> Container {
        let weight = Slider::new(20.0)
            .accessibility_label("Weight")
            .min(100.0)
            .max(900.0)
            .step(1.0)
            .value(400.0)
            .width(px(300.0))
            .height(px(10.0))
            .margin_vertical(px(10.0))
            .on_slider_value_changed(|event| FontWeight(event.value.round() as u16));

        Container::column()
            .row_gap(px(12.0))
            .push(title("Variable Fonts"))
            .push(Text::new(
                "Roboto: drag the slider to explore font weights from 100 to 900.",
            ))
            .push(&self.weight_label)
            .push(weight)
            .push(&self.preview)
    }

    fn update(&mut self, weight: Self::Message) {
        self.preview.set_font_weight(weight);
        self.weight_label.set_text(&format!("Weight: {}", weight.0));
    }
}
