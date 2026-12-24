use std::time::Duration;

use retgui::elements::Text;
use retgui::geometry::Point;
use retgui::style::{Animation, KeyFrame, Repeat, StyleVariant, TimingFunction};
use retgui::{Brush, Color, ColorStop, Gradient};
use retgui_builder::{Component, ElementBuilder};

pub(super) struct AnimationsDemo;

impl Component<Text> for AnimationsDemo {
    type Message = ();

    fn view(&self) -> Text {
        let gameboy_gradient = |start, end| {
            Gradient::new_linear(Point::new(start, 0.0), Point::new(end, 0.0)).color_stops(&[
                ColorStop::new(0.0, Color::from_rgb8(50, 50, 252)),
                ColorStop::new(0.2, Color::from_rgb8(133, 227, 103)),
                ColorStop::new(0.4, Color::from_rgb8(255, 82, 232)),
                ColorStop::new(0.6, Color::from_rgb8(255, 1, 81)),
                ColorStop::new(0.8, Color::from_rgb8(249, 229, 46)),
                ColorStop::new(1.0, Color::from_rgb8(240, 240, 240)),
            ])
        };
        let start = gameboy_gradient(-0.5, 1.0);
        let end = gameboy_gradient(0.0, 1.5);
        let animation = Animation::new(Duration::from_secs(3), Repeat::Forever, TimingFunction::EaseInOut)
            .push(KeyFrame::new(0.0).push(StyleVariant::TextBrush(Brush::Gradient(start.clone()))))
            .push(KeyFrame::new(50.0).push(StyleVariant::TextBrush(Brush::Gradient(end))))
            .push(KeyFrame::new(100.0).push(StyleVariant::TextBrush(Brush::Gradient(start))));

        Text::h1("Animations").font_size(64.0).animations(vec![animation])
    }

    fn update(&mut self, _: ()) {}
}
