use std::cell::{Cell, RefCell};
use std::rc::Rc;

use retgui::drivers::headless::run;
use retgui::elements::{Button, Container, Element, Text, Window};
use retgui::geometry::Size;
use retgui::{RendererType, px};
use retgui_builder::{Component, ElementBuilder};

struct Counter {
    count: usize,
    label: Text,
    views: Rc<Cell<usize>>,
}

enum Message {
    Increment,
}

impl Counter {
    fn new(count: usize) -> Self {
        Self {
            count,
            label: Text::new(&count.to_string()).set_selectable(false),
            views: Rc::new(Cell::new(0)),
        }
    }
}

impl Component<Button> for Counter {
    type Message = Message;

    fn view(&self) -> Button {
        self.views.set(self.views.get() + 1);
        Button::new()
            .width(px(80))
            .height(px(40))
            .push(self.label.clone())
            .on_click(|_| Self::Message::Increment)
    }

    fn update(&mut self, Message::Increment: Self::Message) {
        self.count += 1;
        self.label.clone().set_text(&self.count.to_string());
    }
}

struct Parent {
    count: Rc<Cell<usize>>,
    child_label: Text,
    spare_button: Option<Button>,
}

impl Component<Container> for Parent {
    type Message = Message;

    fn view(&self) -> Container {
        let child = Counter {
            count: 0,
            label: self.child_label.clone(),
            views: Rc::default(),
        };
        Container::new()
            .push(child)
            .push(
                Button::new()
                    .width(px(80))
                    .height(px(40))
                    .on_click(|_| Self::Message::Increment),
            )
            .push(self.spare_button.as_ref().unwrap().clone())
    }

    fn update(&mut self, Message::Increment: Self::Message) {
        self.count.set(self.count.get() + 1);
        if let Some(button) = self.spare_button.take() {
            button.on_click(|_| Self::Message::Increment);
        }
    }
}

#[test]
fn pushing_nested_components_routes_messages_to_their_own_instance() {
    run("nested components", |app| {
        let count = Rc::new(Cell::new(0));
        let child_label = Text::new("0").set_selectable(false);
        let spare = Button::new().width(px(80)).height(px(40));
        let parent = Parent {
            count: count.clone(),
            child_label: child_label.clone(),
            spare_button: Some(spare.clone()),
        };
        let window = Window::new_with_renderer("nested", RendererType::Blank).push(parent);
        let buttons = window.get_first_child().unwrap().get_children();
        app.open(&window, Size::new(320.0, 200.0));

        app.click(&buttons[0]);
        assert_eq!(child_label.text(), "1");
        assert_eq!(count.get(), 0);
        app.click(&buttons[1]);
        app.click(&spare);
        assert_eq!(child_label.text(), "1");
        assert_eq!(count.get(), 2);
    });
}

#[test]
fn pushing_counters_preserves_their_state_and_element_identity() {
    run("component test", |app| {
        let first = Counter::new(0);
        let first_label = first.label.clone();
        let first_views = first.views.clone();
        let second = Counter::new(10);
        let second_label = second.label.clone();
        let second_views = second.views.clone();

        let window = Window::new_with_renderer("counters", RendererType::Blank)
            .push(first)
            .push(second);
        let first = window.get_first_child().unwrap();
        let second = window.get_last_child().unwrap();
        let observed = Rc::new(RefCell::new(Vec::new()));
        first.clone().on_click({
            let observed = observed.clone();
            let label = first_label.clone();
            move |_| observed.borrow_mut().push(label.text())
        });

        app.open(&window, Size::new(320.0, 200.0));
        app.click(&first);
        app.click(&first);
        assert_eq!(*observed.borrow(), ["1", "2"]);
        assert_eq!(first_label.text(), "2");
        assert_eq!(second_label.text(), "10");

        app.click(&second);
        assert_eq!(first_label.text(), "2");
        assert_eq!(second_label.text(), "11");
        assert!(first.get_first_child().unwrap() == first_label.as_dyn_element());
        assert!(second.get_first_child().unwrap() == second_label.as_dyn_element());
        assert_eq!(first_views.get(), 1);
        assert_eq!(second_views.get(), 1);

        window.remove_child(first).unwrap();
        assert_eq!(Rc::strong_count(&first_views), 1);
    });
}
