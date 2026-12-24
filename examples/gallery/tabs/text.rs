use retgui::Color;
use retgui::elements::{Container, Text};
use retgui::style::{FontStyle, FontWeight, TextAlign};
use retgui::theme::ColorRole;
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct TextDemo;

impl Component<Container> for TextDemo {
    type Message = ();

    fn view(&self) -> Container {
        let normal_text = Text::new("Normal Text with a Color").color_role(ColorRole::Primary);
        let bold_text = Text::new("Bold Text").font_weight(FontWeight::BOLD);
        let italic_text = Text::new("Italic Text").font_style(FontStyle::Italic);
        let bold_and_italic_text = Text::new("Bold & Italic Text")
            .font_weight(FontWeight::BOLD)
            .font_style(FontStyle::Italic);

        let underlined_text = Text::new("Underlined Text").underline(Some(2.0), Color::from_rgb8(0, 255, 0), None);

        let left_aligned_text = Text::new("Left").text_align(TextAlign::Left);
        let centered_text = Text::new("Center").text_align(TextAlign::Center);
        let right_aligned_text = Text::new("Right").text_align(TextAlign::Right);

        Container::new()
            .push(title("Text"))
            .push(normal_text)
            .push(bold_text)
            .push(italic_text)
            .push(bold_and_italic_text)
            .push(underlined_text)
            .push(left_aligned_text)
            .push(centered_text)
            .push(right_aligned_text)
    }

    fn update(&mut self, _: ()) {}
}
