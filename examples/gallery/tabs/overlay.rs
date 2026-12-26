use craft::elements::{Button, Container, Text};
use craft::events::Event;
use craft::style::Position;
use craft::theme::ColorRole;
use craft::{Role, auto, px};
use craft_builder::{Component, ElementBuilder, TextBuilder};

use super::title;

pub(super) struct OverlayDemo {
    status: Text,
}

impl OverlayDemo {
    pub(super) fn new() -> Self {
        Self {
            status: Text::new("Click where the cards overlap").accessibility_role(Role::Status),
        }
    }
}

impl Component<Container> for OverlayDemo {
    type Message = &'static str;

    fn view(&self) -> Container {
        let floating_card = Button::new()
            .overlay(true)
            .position(Position::Absolute)
            .inset(px(20.0), auto(), auto(), px(20.0))
            .width(px(150.0))
            .height(px(100.0))
            .padding_all(px(10.0))
            .background_role(ColorRole::Tertiary)
            .push(Text::new("Overlay").selectable(false))
            .on_click(|event| {
                event.stop_propagation();
                "The overlay received the click"
            });

        let normal_card = Button::new()
            .position(Position::Absolute)
            .inset(px(65.0), auto(), auto(), px(90.0))
            .width(px(120.0))
            .height(px(70.0))
            .padding_all(px(10.0))
            .background_role(ColorRole::Primary)
            .push(Text::new("Normal sibling").selectable(false))
            .on_click(|event| {
                event.stop_propagation();
                "The normal sibling received the click"
            });

        Container::column()
            .row_gap(px(8.0))
            .width(px(280.0))
            .min_width(auto())
            .push(title("Overlay"))
            .margin_horizontal(auto())
            .push(
                Container::new()
                    .position(Position::Relative)
                    .width(px(230.0))
                    .height(px(155.0))
                    .background_role(ColorRole::SurfaceContainerHigh)
                    .push(floating_card)
                    .push(normal_card),
            )
            .push(&self.status)
    }

    fn update(&mut self, message: Self::Message) {
        self.status.set_text(message);
    }
}

#[test]
fn switching_tabs_preserves_overlay_status() {
    use super::GalleryExample;
    use super::text::TextDemo;
    use craft::RendererType;
    use craft::drivers::headless::run;
    use craft::elements::{Element, Window};
    use craft::geometry::Size;

    run("Gallery tabs", |test| {
        let overlay = OverlayDemo::new();
        let status = overlay.status.clone();
        let examples = vec![
            GalleryExample::new("Overlay", overlay),
            GalleryExample::new("Text", TextDemo),
        ];
        let card = status.get_previous_sibling().unwrap().get_first_child().unwrap();
        let gallery = crate::gallery_layout(Container::new(), examples);
        let sidebar = gallery.get_last_child().unwrap().get_first_child().unwrap();
        let overlay_button = sidebar.get_first_child().unwrap();
        let text_button = sidebar.get_last_child().unwrap();
        // The sidebar order can change independently of the content order.
        sidebar.swap_child(overlay_button.clone(), text_button.clone()).unwrap();
        let window = Window::new_with_renderer("Gallery", RendererType::Blank).push(gallery);
        test.open(&window, Size::new(900.0, 600.0));
        test.click(&card);
        assert_eq!(Text::text(&status), "The overlay received the click");
        test.click(&text_button.get_first_child().unwrap());
        assert_eq!(status.get_computed_box_transformed().border_rectangle().height(), 0.0);
        test.click(&overlay_button);
        assert!(status.get_computed_box_transformed().border_rectangle().height() > 0.0);
        assert_eq!(Text::text(&status), "The overlay received the click");
    });
}
