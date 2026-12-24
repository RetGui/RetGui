use retgui::elements::{Container, Slider, SliderDirection, Text};
use retgui::{Color, px};
use retgui_builder::{Component, ElementBuilder, SliderBuilder};

use super::title;

pub(super) struct SlidersDemo;

impl Component<Container> for SlidersDemo {
    type Message = ();

    fn view(&self) -> Container {
        let horizontal = Text::new("Horizontal");
        let olive = Text::new("Olive track");
        let vertical = Text::new("Vertical");
        let slider_1 = Slider::new(20.0)
            .accessibility_labelled_by(&horizontal)
            .value(70.0)
            .width(px(100.0))
            .height(px(10.0));

        let br = (0.0, 0.0);
        let slider_2 = Slider::new(14.0)
            .accessibility_labelled_by(&olive)
            .value(20.0)
            .width(px(100.0))
            .height(px(10.0))
            .track_color(Color::from_rgb8(120, 150, 0))
            .border_radius(br, br, br, br)
            .thumb_border_radius(br, br, br, br);

        let slider_3 = Slider::new(20.0)
            .accessibility_labelled_by(&vertical)
            .value(70.0)
            .width(px(10.0))
            .height(px(100.0))
            .direction(SliderDirection::Vertical);

        Container::column()
            .row_gap(px(15.0))
            .push(title("Sliders"))
            .push(horizontal)
            .push(slider_1)
            .push(olive)
            .push(slider_2)
            .push(vertical)
            .push(slider_3)
    }

    fn update(&mut self, _: ()) {}
}
