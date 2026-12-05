//! Run with `cargo run -p checklist`.

use retgui::elements::{Button, Checkbox, Container, DynElement, Element, Text, TextInput, Window};
use retgui::events::{Code, ElementState, Event};
use retgui::style::{AlignItems, AlignSelf, FlexDirection, FontWeight, Overflow};
use retgui::{Color, RetGuiOptions, pct, px, retgui_main, rgb};
use retgui_builder::{Component, ElementBuilder, TextInputBuilder};

#[cfg(test)]
mod tests;

struct Checklist {
    rows: Container,
    completed: Vec<DynElement>,
}

enum ChecklistMessage {
    Toggled { row: DynElement, checked: bool },
    ClearCompleted,
}

impl Checklist {
    fn new() -> Self {
        Self {
            rows: column().id("tasks").min_height(px(0)).overflow_y(Overflow::Scroll),
            completed: Vec::new(),
        }
    }
}

impl Component<Container> for Checklist {
    type Message = ChecklistMessage;

    fn view(&self) -> Container {
        for title in ["Buy groceries", "Water the plants"] {
            self.rows.clone().push(TaskRow::new(title));
        }
        let clear = Button::new()
            .id("clear-completed")
            .accessibility_name("Clear completed")
            .align_self(AlignSelf::Start)
            .padding_vertical(px(8))
            .push(
                Text::new("Clear completed")
                    .color(rgb(44, 82, 112))
                    .set_selectable(false),
            )
            .on_click(|_| ChecklistMessage::ClearCompleted);

        let panel = column()
            .width(pct(100))
            .max_width(px(560))
            .max_height(pct(100))
            .padding_all(px(24))
            .row_gap(px(16))
            .border_radius_all((12.0, 12.0))
            .background_color(Color::WHITE)
            .push(Text::new("Checklist").font_size(28.0).font_weight(FontWeight::BOLD))
            .push(TaskEntry::new(self.rows.clone()))
            .push(self.rows.clone())
            .push(clear)
            .on_checkbox_toggled(|event| ChecklistMessage::Toggled {
                row: event.target(),
                checked: event.status,
            });
        column()
            .width(pct(100))
            .height(pct(100))
            .padding_all(px(20))
            .align_items(AlignItems::Center)
            .background_color(rgb(240, 244, 247))
            .push(panel)
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            ChecklistMessage::Toggled { row, checked: true } => self.completed.push(row),
            ChecklistMessage::Toggled {
                row,
                checked: false,
            } => self.completed.retain(|other| *other != row),
            ChecklistMessage::ClearCompleted => {
                for row in self.completed.drain(..) {
                    self.rows
                        .remove_child(row)
                        .expect("completed task belongs to this list");
                }
            }
        }
    }
}

struct TaskEntry {
    input: TextInput,
    rows: Container,
}

enum EntryMessage {
    Add,
    Ignore,
}

impl TaskEntry {
    fn new(rows: Container) -> Self {
        Self {
            input: TextInput::new("")
                .id("task-input")
                .accessibility_name("New task")
                .multiline(false),
            rows,
        }
    }
}

impl Component<Container> for TaskEntry {
    type Message = EntryMessage;

    fn view(&self) -> Container {
        let add = Button::new()
            .id("add-task")
            .accessibility_name("Add task")
            .padding_horizontal(px(16))
            .align_items(AlignItems::Center)
            .border_radius_all((6.0, 6.0))
            .background_color(rgb(31, 96, 124))
            .push(Text::new("Add").color(Color::WHITE).set_selectable(false))
            .on_click(|_| EntryMessage::Add);
        let field = Container::new()
            .column_gap(px(8))
            .push(
                self.input
                    .clone()
                    .flex_grow(1.0)
                    .min_width(px(0))
                    .height(px(40))
                    .padding_all(px(8)),
            )
            .push(add)
            .on_keyboard_input(|event| {
                if event.state == ElementState::Pressed
                    && !event.is_composing
                    && !event.repeat
                    && matches!(event.code, Code::Enter | Code::NumpadEnter)
                    && event.target().get_id().as_deref() == Some("task-input")
                {
                    event.prevent_default();
                    EntryMessage::Add
                } else {
                    EntryMessage::Ignore
                }
            });
        column().row_gap(px(6)).push(Text::new("New task")).push(field)
    }

    fn update(&mut self, message: Self::Message) {
        if let EntryMessage::Add = message {
            let input = self.input.get_text();
            let title = input.trim();
            if !title.is_empty() {
                self.rows.clone().push(TaskRow::new(title));
                self.input.set_text("");
            }
            self.input.focus_element();
        }
    }
}

struct TaskRow {
    label: Text,
}

impl TaskRow {
    fn new(title: &str) -> Self {
        Self {
            label: Text::new(title).set_selectable(false),
        }
    }
}

impl Component<Checkbox> for TaskRow {
    type Message = bool;

    fn view(&self) -> Checkbox {
        Checkbox::new(&self.label.text(), false)
            .min_height(px(38))
            .flex_shrink(0.0)
            .align_items(AlignItems::Center)
            .push(self.label.clone())
            .on_checkbox_toggled(|event| event.status)
    }

    fn update(&mut self, checked: bool) {
        self.label
            .set_color(if checked { rgb(96, 112, 122) } else { Color::BLACK });
    }
}

fn column() -> Container {
    Container::new().flex_direction(FlexDirection::Column)
}

fn main() {
    Window::new("Checklist")
        .width(pct(100))
        .height(pct(100))
        .push(Checklist::new());
    retgui_main(RetGuiOptions::basic("Checklist"));
}
