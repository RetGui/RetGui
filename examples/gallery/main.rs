use std::cell::RefCell;
use std::rc::Rc;

use retgui::elements::{Button, Container, DynElement, Element, Text, Window};
use retgui::events::Event;
use retgui::style::{AlignItems, Display, Overflow};
use retgui::theme::{ColorRole, ShapeRole};
use retgui::{RetGuiOptions, Role, pct, px, retgui_main};
use retgui_builder::{ElementBuilder, TextBuilder};
use util::setup_logging;

use tabs::{GalleryExample, ThemingDemo};

mod tabs;

#[derive(Clone)]
struct NavigationSelection {
    active: Rc<RefCell<DynElement>>,
}

impl NavigationSelection {
    fn new(active: DynElement) -> Self {
        Self {
            active: Rc::new(RefCell::new(active)),
        }
    }

    fn select(&self, target: DynElement) {
        let previous = self.active.replace(target.clone());
        style_navigation_button(previous, false);
        style_navigation_button(target, true);
    }
}

fn navigation_background(selected: bool) -> ColorRole {
    if selected {
        ColorRole::SecondaryContainer
    } else {
        ColorRole::SurfaceContainerLow
    }
}

fn style_navigation_button(button: impl Element, selected: bool) {
    button.set_background_role(navigation_background(selected));
}

fn navigation_button(label: &str, selected: bool) -> Button {
    Button::new()
        .accessibility_label(label)
        .display(Display::Flex)
        .align_items(AlignItems::Center)
        .width(pct(100))
        .min_height(px(38.0))
        .padding_horizontal(px(14.0))
        .border_width_all(px(0.0))
        .shape_role(ShapeRole::Small)
        .background_role(navigation_background(selected))
        .push(Text::new(label).selectable(false))
}

fn sidebar() -> Container {
    Container::column()
        .accessibility_role(Role::Navigation)
        .accessibility_label("Examples")
        .flex_shrink(0.0)
        .width(px(176))
        .max_width(pct(40))
        .height(pct(100))
        .padding(px(12.0), px(8.0), px(12.0), px(8.0))
        .row_gap(px(3.0))
        .border_width(px(0.0), px(1.0), px(0.0), px(0.0))
        .border_role(ColorRole::OutlineVariant)
        .background_role(navigation_background(false))
        .overflow(Overflow::Clip, Overflow::Scroll)
}

fn content_pane() -> Container {
    Container::column()
        .accessibility_role(Role::Main)
        .flex_grow(1.0)
        .min_width(px(0))
        .width(pct(100))
        .height(pct(100))
        .overflow(Overflow::Clip, Overflow::Clip)
}

fn select_example(examples: &[GalleryExample], selected_index: usize) {
    for (index, example) in examples.iter().enumerate() {
        example.section.clone().display(if index == selected_index {
            Display::Flex
        } else {
            Display::None
        });
    }
}

fn gallery() -> Container {
    let studio = ThemingDemo::new();
    gallery_layout(studio.header("RetGui Gallery"), tabs::examples(studio))
}

fn gallery_layout(header: Container, examples: Vec<GalleryExample>) -> Container {
    let examples = Rc::new(examples);
    let sidebar = sidebar();
    let content = content_pane();
    let buttons = examples
        .iter()
        .enumerate()
        .map(|(index, example)| navigation_button(example.label, index == 0))
        .collect::<Vec<_>>();
    let selection = NavigationSelection::new(
        buttons
            .first()
            .expect("the gallery must contain at least one example")
            .as_dyn_element(),
    );

    select_example(&examples, 0);

    for (index, (example, button)) in examples.iter().zip(buttons).enumerate() {
        let examples = examples.clone();
        let selection = selection.clone();

        button.clone().on_click(move |event| {
            select_example(&examples, index);
            selection.select(event.current_target());
            event.stop_propagation();
        });

        sidebar.clone().push(button);
        content.clone().push(example.section.clone());
    }

    Container::column()
        .width(pct(100))
        .height(pct(100))
        .background_role(ColorRole::Surface)
        .push(header)
        .push(
            Container::row()
                .flex_grow(1.0)
                .min_height(px(0))
                .overflow(Overflow::Clip, Overflow::Clip)
                .push(sidebar)
                .push(content),
        )
}

pub fn main() {
    setup_logging();

    Window::new("Gallery")
        .display(Display::Flex)
        .overflow(Overflow::Clip, Overflow::Clip)
        .width(pct(100))
        .height(pct(100))
        .push(gallery());

    retgui_main(RetGuiOptions::basic("Gallery"));
}
