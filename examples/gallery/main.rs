use craft::elements::{Button, Container, DynElement, Element, Text, Window};
use craft::events::Event;
use craft::style::{AlignItems, Display, Overflow};
use craft::theme::{ColorRole, ShapeRole};
use craft::{CraftOptions, Role, craft_main, pct, px};
use craft_builder::{Component, ElementBuilder, TextBuilder};
use util::setup_logging;

use tabs::{GalleryExample, ThemingDemo};

mod tabs;

#[derive(Clone)]
struct Tab {
    button: Button,
    section: Container,
}

impl Tab {
    fn new(example: GalleryExample) -> Self {
        let button = Button::new()
            .accessibility_label(example.label)
            .display(Display::Flex)
            .align_items(AlignItems::Center)
            .width(pct(100))
            .min_height(px(38.0))
            .padding_horizontal(px(14.0))
            .border_width_all(px(0.0))
            .shape_role(ShapeRole::Small)
            .push(Text::new(example.label).selectable(false));
        Self {
            button,
            section: example.section,
        }
    }

    fn set_selected(&self, selected: bool) {
        self.button.set_background_role(if selected {
            ColorRole::SecondaryContainer
        } else {
            ColorRole::SurfaceContainerLow
        });
        self.section
            .set_display(if selected { Display::Flex } else { Display::None });
    }
}

struct Navigation {
    tabs: Vec<Tab>,
    active: Tab,
}

impl Component<Container> for Navigation {
    type Message = Option<DynElement>;

    fn view(&self) -> Container {
        // Listen on the sidebar so the buttons held by this component don't own its callback.
        let sidebar = sidebar().on_click(|event| {
            let sidebar = event.current_target();
            let mut target = event.target();
            // A click on a label starts at the text inside the button.
            while target != sidebar {
                let parent = target.get_parent().ok()?;
                if parent == sidebar {
                    event.stop_propagation();
                    return Some(target);
                }
                target = parent;
            }
            None
        });
        for tab in &self.tabs {
            tab.set_selected(tab.button.as_dyn_element() == self.active.button);
            sidebar.push_child(&tab.button);
        }
        sidebar
    }

    fn update(&mut self, button: Self::Message) {
        let Some(button) = button else { return };
        if button == self.active.button {
            return;
        }
        if let Some(tab) = self.tabs.iter().find(|tab| button == tab.button) {
            self.active.set_selected(false);
            tab.set_selected(true);
            self.active = tab.clone();
        }
    }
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
        .background_role(ColorRole::SurfaceContainerLow)
        .overflow(Overflow::Clip, Overflow::Scroll)
}

fn gallery() -> Container {
    let studio = ThemingDemo::new();
    gallery_layout(studio.header("Craft Gallery"), tabs::examples(studio))
}

fn gallery_layout(header: Container, examples: Vec<GalleryExample>) -> Container {
    let tabs: Vec<_> = examples.into_iter().map(Tab::new).collect();
    let active = tabs
        .first()
        .expect("the gallery must contain at least one example")
        .clone();
    let content = Container::column()
        .accessibility_role(Role::Main)
        .flex_grow(1.0)
        .min_width(px(0))
        .width(pct(100))
        .height(pct(100))
        .overflow(Overflow::Clip, Overflow::Clip)
        .extend(tabs.iter().map(|tab| &tab.section));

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
                .push(Navigation { tabs, active })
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

    craft_main(CraftOptions::basic("Gallery"));
}
