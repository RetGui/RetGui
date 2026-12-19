mod words;

use rand::rng;
use rand::rngs::ThreadRng;
use rand::seq::IndexedRandom;

use retgui::elements::{Button, Container, DynElement, Element, Text, Window};
use retgui::events::Event;
use retgui::style::{AlignItems, Display, FlexDirection, FlexWrap, FontWeight, JustifyContent, Overflow};
use retgui::{Color, RetGuiOptions, pct, px, retgui_main, rgb};

use retgui_builder::{Component, ElementBuilder, TextBuilder};

use words::{ADJECTIVES, COLOURS, NOUNS};

struct Benchmark {
    next_id: usize,
    rng: ThreadRng,
    rows: Vec<Row>,
    selected: Option<usize>,
    hovered: Option<usize>,
    data_list: Container,
}

struct Row {
    id: usize,
    element: Container,
    label: String,
    label_text: Text,
}

impl Row {
    fn new(id: usize, label: String, index: usize) -> Self {
        let link = rgb(51, 122, 183);
        let label_text = Text::new(&label).font_size(14.0).color(link).selectable(false);
        let select = Button::new()
            .id(&format!("select-{id}"))
            .accessibility_label(&format!("Select row {id}"))
            .display(Display::Block)
            .width(pct(100.0 / 3.0))
            .min_width(px(100))
            .padding_all(px(8))
            .push(label_text.clone());
        let remove = Button::new()
            .id(&format!("remove-{id}"))
            .accessibility_label(&format!("Remove row {id}"))
            .width(pct(100.0 / 12.0))
            .min_width(px(32))
            .padding_all(px(8))
            .push(
                Text::new("×")
                    .font_size(18.0)
                    .font_weight(FontWeight::BOLD)
                    .color(link)
                    .selectable(false),
            );
        let element = Container::new()
            .id(&format!("row-{id}"))
            .width(pct(100))
            .min_height(px(37))
            .border_width(px(1), px(0), px(0), px(0))
            .border_color_all(rgb(221, 221, 221))
            .background_color(Self::background(index, false, false))
            .push(
                Text::new(&id.to_string())
                    .width(pct(100.0 / 12.0))
                    .min_width(px(56))
                    .padding_all(px(8))
                    .font_size(14.0)
                    .color(rgb(51, 51, 51)),
            )
            .push(select)
            .push(remove);
        Self {
            id,
            element,
            label,
            label_text,
        }
    }

    fn background(index: usize, selected: bool, hovered: bool) -> Color {
        match (selected, hovered) {
            (true, true) => rgb(235, 204, 204),
            (true, false) => rgb(242, 222, 222),
            (false, true) => rgb(245, 245, 245),
            _ if index.is_multiple_of(2) => rgb(249, 249, 249),
            _ => Color::WHITE,
        }
    }
}

#[derive(Clone, Copy)]
enum Message {
    Create(usize),
    Append(usize),
    UpdateEveryTenth,
    Clear,
    SwapRows,
    Select(usize),
    Hover(Option<usize>),
    Remove(usize),
    Ignore,
}

impl Benchmark {
    fn new() -> Self {
        Self {
            next_id: 1,
            rng: rng(),
            rows: Vec::new(),
            selected: None,
            hovered: None,
            data_list: Container::new()
                .id("tbody")
                .display(Display::Block)
                .width(pct(100)),
        }
    }

    fn append_rows(&mut self, count: usize) {
        self.rows.reserve(count);
        for _ in 0..count {
            let label = format!(
                "{} {} {}",
                ADJECTIVES.choose(&mut self.rng).unwrap(),
                COLOURS.choose(&mut self.rng).unwrap(),
                NOUNS.choose(&mut self.rng).unwrap()
            );
            let row = Row::new(self.next_id, label, self.rows.len());
            self.next_id += 1;
            self.data_list.push_child(row.element.clone());
            self.rows.push(row);
        }
    }

    fn clear(&mut self) {
        self.data_list.remove_all_children();
        self.rows.clear();
        self.selected = None;
        self.hovered = None;
    }

    fn table(&self) -> Container {
        // Delegate through the wrapper so retained rows don't own their component's listeners.
        let target_id = |target: DynElement| target.get_id().or_else(|| target.get_parent().ok()?.get_id());
        Container::new()
            .width(pct(100))
            .push(self.data_list.clone())
            .on_pointer_moved(move |event| {
                let cell = target_id(event.target());
                Message::Hover(cell.as_deref().and_then(|cell| cell.split_once('-')?.1.parse().ok()))
            })
            .on_pointer_leave(|_| Message::Hover(None))
            .on_click(move |event| {
                let cell = target_id(event.target());
                let Some((action, id)) = cell.as_deref().and_then(|name| name.split_once('-')) else {
                    return Message::Ignore;
                };
                match (action, id.parse()) {
                    ("select", Ok(id)) => Message::Select(id),
                    ("remove", Ok(id)) => Message::Remove(id),
                    _ => Message::Ignore,
                }
            })
    }

    fn color_row(&self, index: usize) {
        let row = &self.rows[index];
        row.element.set_background_color(Row::background(
            index,
            self.selected == Some(row.id),
            self.hovered == Some(row.id),
        ));
    }

    fn refresh_row(&self, id: Option<usize>) {
        if let Some(index) = id.and_then(|id| self.rows.iter().position(|row| row.id == id)) {
            self.color_row(index);
        }
    }
}

impl Component<Container> for Benchmark {
    type Message = Message;

    fn view(&self) -> Container {
        let title = Container::new()
            .flex_basis(px(425))
            .flex_grow(1.0)
            .min_width(px(0))
            .push(
                Text::new(r#"RetGui-"keyed""#)
                    .margin(px(20), px(0), px(10), px(0))
                    .font_size(40.0)
                    .font_weight(FontWeight::MEDIUM)
                    .color(rgb(51, 51, 51)),
            );

        let header = Container::new()
            .width(pct(100))
            .wrap(FlexWrap::Wrap)
            .align_items(AlignItems::Start)
            .padding(px(10), pct(5), px(10), pct(5))
            .background_color(rgb(238, 238, 238))
            .border_radius_all((6.0, 6.0))
            .push(title)
            .push(build_buttons());

        let page = Container::new()
            .width(pct(100))
            .max_width(px(1170))
            .flex_shrink(0.0)
            .flex_direction(FlexDirection::Column)
            .padding_horizontal(px(15))
            .row_gap(px(30))
            .push(header)
            .push(self.table());

        Container::new()
            .width(pct(100))
            .height(pct(100))
            .overflow(Overflow::Visible, Overflow::Scroll)
            .flex_direction(FlexDirection::Column)
            .align_items(AlignItems::Center)
            .padding_vertical(px(10))
            .background_color(Color::WHITE)
            .push(page)
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Create(count) => {
                self.clear();
                self.append_rows(count);
            }
            Message::Append(count) => self.append_rows(count),
            Message::UpdateEveryTenth => {
                for row in self.rows.iter_mut().step_by(10) {
                    row.label.push_str(" \u{200B}!!!");
                    row.label_text.set_text(&row.label);
                }
            }
            Message::Clear => self.clear(),
            Message::SwapRows => {
                if self.rows.len() > 998 {
                    self.data_list
                        .swap_child(
                            self.rows[1].element.as_dyn_element(),
                            self.rows[998].element.as_dyn_element(),
                        )
                        .expect("both rows belong to the data list");
                    self.rows.swap(1, 998);
                    self.color_row(1);
                    self.color_row(998);
                }
            }
            Message::Select(id) => {
                if self.selected != Some(id) {
                    let previous = self.selected.replace(id);
                    self.refresh_row(previous);
                    self.refresh_row(self.selected);
                }
            }
            Message::Hover(id) => {
                if self.hovered != id {
                    let previous = std::mem::replace(&mut self.hovered, id);
                    self.refresh_row(previous);
                    self.refresh_row(id);
                }
            }
            Message::Remove(id) => {
                if let Some(index) = self.rows.iter().position(|row| row.id == id) {
                    let row = self.rows.remove(index);
                    self.data_list
                        .remove_child(row.element.as_dyn_element())
                        .expect("row belongs to the data list");
                    if self.selected == Some(id) {
                        self.selected = None;
                    }
                    if self.hovered == Some(id) {
                        self.hovered = None;
                    }
                    for shifted in index..self.rows.len() {
                        self.color_row(shifted);
                    }
                }
            }
            Message::Ignore => {}
        }
    }
}

fn build_buttons() -> Container {
    let control = |id: &str, label: &str, message: Message| {
        let button = Button::new()
            .id(id)
            .accessibility_label(label)
            .width(pct(100))
            .min_height(px(34))
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .background_color(rgb(51, 122, 183))
            .border_color_all(rgb(46, 109, 164))
            .border_width_all(px(1))
            .border_radius_all((4.0, 4.0))
            .on_pointer_enter(|event| event.current_target().set_background_color(rgb(40, 96, 144)))
            .on_pointer_leave(|event| event.current_target().set_background_color(rgb(51, 122, 183)))
            .on_click(move |_| message)
            .push(Text::new(label).font_size(14.0).color(Color::WHITE).selectable(false));
        Container::new()
            .width(pct(50))
            .min_width(px(155))
            .flex_grow(1.0)
            .padding_all(px(5))
            .push(button)
    };

    Container::new()
        .flex_basis(px(425))
        .flex_grow(1.0)
        .min_width(px(0))
        .wrap(FlexWrap::Wrap)
        .push(control("run", "Create 1,000 rows", Message::Create(1_000)))
        .push(control("runlots", "Create 10,000 rows", Message::Create(10_000)))
        .push(control("add", "Append 1,000 rows", Message::Append(1_000)))
        .push(control("update", "Update every 10th row", Message::UpdateEveryTenth))
        .push(control("clear", "Clear", Message::Clear))
        .push(control("swaprows", "Swap Rows", Message::SwapRows))
}

#[cfg(not(target_os = "android"))]
fn main() {
    Window::new("JsFrameworkBench").push(Benchmark::new());
    retgui_main(RetGuiOptions::basic("jsframeworkbench"));
}
