use retgui::elements::{Container, Text};
use retgui::geometry::Point;
use retgui::style::FontWeight;
use retgui::{Color, ColorStop, Gradient, Role, px};
use retgui_builder::{Component, ElementBuilder};

use super::title;

pub(super) struct GradientsDemo;

impl Component<Container> for GradientsDemo {
    type Message = ();

    fn view(&self) -> Container {
        let linear = Gradient::new_linear(Point::new(0.0, 0.0), Point::new(1.0, 0.0)).color_stops(&[
            ColorStop::new(0.0, Color::from_rgb8(120, 0, 200)),
            ColorStop::new(0.45, Color::from_rgb8(35, 127, 183)),
            ColorStop::new(1.0, Color::from_rgb8(255, 0, 0)),
        ]);

        let radial = Gradient::new_radial(Point::new(0.5, 0.5), 0.0, Point::new(0.5, 0.5), 0.75).color_stops(&[
            ColorStop::new(0.0, Color::from_rgb8(255, 245, 157)),
            ColorStop::new(0.55, Color::from_rgb8(255, 112, 67)),
            ColorStop::new(1.0, Color::from_rgb8(74, 20, 140)),
        ]);

        let sweep = Gradient::new_sweep(Point::new(0.5, 0.5), 0.0, std::f32::consts::TAU).color_stops(&[
            ColorStop::new(0.0, Color::from_rgb8(244, 67, 54)),
            ColorStop::new(0.33, Color::from_rgb8(76, 175, 80)),
            ColorStop::new(0.66, Color::from_rgb8(33, 150, 243)),
            ColorStop::new(1.0, Color::from_rgb8(244, 67, 54)),
        ]);

        let linear_box = Container::new()
            .accessibility_role(Role::Image)
            .accessibility_label("Linear gradient from purple through blue to red")
            .width(px(140.0))
            .height(px(90.0))
            .border_radius_all((8.0, 8.0))
            .background_gradient(linear.clone());

        let radial_box = Container::new()
            .accessibility_role(Role::Image)
            .accessibility_label("Radial gradient from yellow through orange to purple")
            .width(px(140.0))
            .height(px(90.0))
            .border_radius_all((8.0, 8.0))
            .background_gradient(radial);

        let sweep_box = Container::new()
            .accessibility_role(Role::Image)
            .accessibility_label("Sweep gradient with red, green and blue around a central point")
            .width(px(140.0))
            .height(px(90.0))
            .border_radius_all((8.0, 8.0))
            .background_gradient(sweep);

        let gradient_text = Text::new("Gradient Text")
            .font_weight(FontWeight::BOLD)
            .text_gradient(linear.clone());

        let underline_text = Text::new("Gradient Underline").underline_gradient(Some(3.0), linear, None);

        Container::column()
            .row_gap(px(10.0))
            .push(title("Gradients"))
            .push(gradient_text)
            .push(underline_text)
            .push(
                Container::row()
                    .gap(px(10.0), px(10.0))
                    .push(linear_box)
                    .push(radial_box)
                    .push(sweep_box),
            )
    }

    fn update(&mut self, _: ()) {}
}
