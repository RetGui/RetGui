pub(super) use theming::ThemingDemo;

use retgui::elements::{AsElement, Container, Text};
use retgui::style::Overflow;
use retgui::{pct, px};
use retgui_builder::{Component, ElementBuilder};

mod animations;
mod async_weather;
mod audio;
mod box_shadows;
mod calendar;
mod checkboxes;
mod collapsible;
mod dropdown;
mod gradients;
mod image;
mod multiple_windows;
mod overlay;
mod radio_buttons;
mod scrollable;
mod sliders;
mod text;
mod text_input;
mod theming;
mod tinyvg;
mod variable_fonts;
mod video;

pub(super) struct GalleryExample {
    pub(super) label: &'static str,
    pub(super) section: Container,
}

impl GalleryExample {
    fn new<Root: AsElement>(label: &'static str, component: impl Component<Root>) -> Self {
        Self::section(label, component.mount())
    }

    fn titled<Root: AsElement>(label: &'static str, component: impl Component<Root>) -> Self {
        let content = Container::column().row_gap(px(12)).push(title(label)).push(component);

        Self::section(label, content)
    }

    fn section(label: &'static str, child: impl AsElement) -> Self {
        let section = Container::column()
            .flex_grow(1.0)
            .width(pct(100))
            .height(pct(100))
            .padding_all(px(32))
            .overflow(Overflow::Clip, Overflow::Scroll)
            .push(child);

        Self { label, section }
    }
}

fn title(label: &str) -> Text {
    Text::h1(label).margin(px(0), px(0), px(5), px(0))
}

pub(super) fn examples(studio: ThemingDemo) -> Vec<GalleryExample> {
    vec![
        GalleryExample::new("Theming", studio),
        GalleryExample::new("Animations", animations::AnimationsDemo),
        GalleryExample::titled("Audio", audio::AudioDemo),
        GalleryExample::titled("Video", video::VideoDemo),
        GalleryExample::titled("Calendar", calendar::CalendarDemo),
        GalleryExample::new("Text Input", text_input::TextInputDemo::new()),
        GalleryExample::new("Dropdown", dropdown::DropdownDemo),
        GalleryExample::new("Text", text::TextDemo),
        GalleryExample::new("Variable Fonts", variable_fonts::VariableFontsDemo::new()),
        GalleryExample::new("TinyVG", tinyvg::TinyVgDemo),
        GalleryExample::new("Image", image::ImageDemo),
        GalleryExample::new("Gradients", gradients::GradientsDemo),
        GalleryExample::new("Box Shadows", box_shadows::BoxShadowsDemo),
        GalleryExample::new("Async", async_weather::AsyncWeatherDemo::new()),
        GalleryExample::new("Overlay", overlay::OverlayDemo::new()),
        GalleryExample::new("Sliders", sliders::SlidersDemo),
        GalleryExample::new("Radio Buttons", radio_buttons::RadioButtonsDemo::new()),
        GalleryExample::new("Checkboxes", checkboxes::CheckboxesDemo),
        GalleryExample::titled("Collapsible", collapsible::CollapsibleDemo),
        GalleryExample::new("Scrollable", scrollable::ScrollableDemo::new()),
        GalleryExample::new("Multiple Windows", multiple_windows::MultipleWindowsDemo),
    ]
}

#[test]
fn gallery_navigation_preserves_block_and_flex_layouts() {
    use retgui::RendererType;
    use retgui::drivers::headless::run;
    use retgui::elements::{DynElement, Element, Window};
    use retgui::geometry::Size;

    run("Gallery layout", |test| {
        let studio = ThemingDemo::new();
        let header = studio.header("RetGui Gallery");
        let examples = vec![
            GalleryExample::new("Text", text::TextDemo),
            GalleryExample::new("Theming", studio),
            GalleryExample::new("Gradients", gradients::GradientsDemo),
        ];
        let lines = examples[0].section.get_first_child().unwrap();
        let gradients = examples[2].section.get_first_child().unwrap();
        let gallery = crate::gallery_layout(header, examples);
        let sidebar = gallery.get_last_child().unwrap().get_first_child().unwrap();
        let window = Window::new_with_renderer("Gallery", RendererType::Blank).push(gallery);
        test.open(&window, Size::new(900.0, 600.0));

        let bounds = |element: &DynElement| element.get_computed_box_transformed().border_rectangle();
        let rows = lines.get_children();
        assert!(bounds(&rows[0]).height() > 0.0);
        assert!(bounds(&rows[0]).left() >= bounds(&sidebar).right());
        for pair in rows.windows(2) {
            assert!(bounds(&pair[0]).bottom() <= bounds(&pair[1]).top());
        }

        test.click(&sidebar.get_last_child().unwrap());
        let swatches = gradients.get_last_child().unwrap().get_children();
        assert!(bounds(&swatches[0]).width() > 0.0);
        for pair in swatches.windows(2) {
            assert!(bounds(&pair[0]).right() < bounds(&pair[1]).left());
        }
    });
}
