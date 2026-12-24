use retgui::elements::{Checkbox, CheckboxGroup, Collapsible, CollapsibleTitle, Container, Element, Text};
use retgui::events::{ClickTrigger, Event};
use retgui::style::{AlignItems, Display, FlexDirection, FontWeight, JustifyContent, TextAlign};
use retgui::theme::ColorRole;
use retgui::{pct, px, rgb};
use retgui_builder::{CollapsibleBuilder, Component, ElementBuilder, TextBuilder};

pub(super) struct CollapsibleDemo;

impl Component<Container> for CollapsibleDemo {
    type Message = ();

    fn view(&self) -> Container {
        Container::column()
            .max_width(px(380))
            .row_gap(px(12))
            .push(packing_list())
            .push(
                Text::new("File tree")
                    .font_weight(FontWeight::SEMIBOLD)
                    .margin(px(12), px(0), px(0), px(0)),
            )
            .push(file_tree())
            .push(external_title())
    }

    fn update(&mut self, _: ()) {}
}

fn external_title() -> Container {
    let action = Text::new("Hide output")
        .font_size(14.0)
        .font_weight(FontWeight::SEMIBOLD)
        .text_align(TextAlign::Center)
        .min_width(px(84))
        .color(rgb(18, 85, 155))
        .selectable(false);
    let title = CollapsibleTitle::new()
        .padding(px(8), px(12), px(8), px(12))
        .background_color(rgb(229, 241, 253))
        .border_radius_all((6.0, 6.0))
        .push(&action);
    let toolbar = Container::row()
        .align_items(AlignItems::Center)
        .justify_content(JustifyContent::SpaceBetween)
        .column_gap(px(12))
        .push(Text::new("External title").font_weight(FontWeight::SEMIBOLD))
        .push(&title);

    let code = Text::new("fn main() {\n    println!(\"Hello, RetGui!\");\n}")
        .font_family("monospace")
        .font_size(15.0)
        .color(rgb(241, 245, 249))
        .background_color(rgb(30, 41, 59))
        .border_radius_all((6.0, 6.0))
        .padding_all(px(14));
    let output = Collapsible::new()
        .expanded(true)
        .content(
            Container::row()
                .align_items(AlignItems::Center)
                .width(pct(100))
                .column_gap(px(16))
                .padding_all(px(12))
                .border_width(px(0), px(0), px(0), px(3))
                .border_color_all(rgb(18, 85, 155))
                .background_color(rgb(241, 247, 253))
                .push(
                    Text::new("Output")
                        .font_size(14.0)
                        .font_weight(FontWeight::SEMIBOLD)
                        .color(rgb(18, 85, 155)),
                )
                .push(Text::new("Hello, RetGui!").font_family("monospace")),
        )
        .on_toggle(move |event| {
            action.set_text(if event.collapsed() {
                "Show output"
            } else {
                "Hide output"
            });
        });
    title.set_target(Some(&output));

    Container::column()
        .margin(px(12), px(0), px(0), px(0))
        .row_gap(px(10))
        .push(toolbar)
        .push(code)
        .push(output)
}

fn packing_list() -> Collapsible {
    let action = Text::new("Show")
        .font_size(14.0)
        .color_role(ColorRole::OnSecondaryContainer)
        .selectable(false);
    let title = CollapsibleTitle::new()
        .accessibility_label("Show packing list")
        .display(Display::Flex)
        .align_items(AlignItems::Center)
        .justify_content(JustifyContent::SpaceBetween)
        .width(pct(100))
        .padding(px(12), px(16), px(12), px(16))
        .background_role(ColorRole::SecondaryContainer)
        .border_radius_all((6.0, 6.0))
        .push(
            Text::new("Packing list")
                .font_weight(FontWeight::SEMIBOLD)
                .selectable(false),
        )
        .push(&action);

    Collapsible::new()
        .display(Display::Flex)
        .flex_direction(FlexDirection::Column)
        .push(&title)
        .content(
            CheckboxGroup::new("Packing list")
                .display(Display::Flex)
                .flex_direction(FlexDirection::Column)
                .row_gap(px(12))
                .padding_all(px(16))
                .push(labeled_checkbox("Passport", true))
                .push(labeled_checkbox("Phone charger", false))
                .push(labeled_checkbox("Headphones", false)),
        )
        .on_toggle(move |event| {
            if event.target() == event.current_target() {
                let opening = !event.collapsed();
                action.set_text(if opening { "Hide" } else { "Show" });
                title.set_accessibility_label(if opening {
                    "Hide packing list"
                } else {
                    "Show packing list"
                });
            }
        })
}

fn labeled_checkbox(label: &str, checked: bool) -> Checkbox {
    Checkbox::new(label, checked).push(Text::new(label).selectable(false))
}

fn file_tree() -> Collapsible {
    let file = |name: &str| Text::new(name).font_size(15.0).padding(px(4), px(0), px(4), px(22));

    folder(
        "counter",
        true,
        Container::column()
            .push(folder(
                "src",
                true,
                Container::column().push(file("main.rs")).push(file("app.rs")),
            ))
            .push(folder(
                "assets",
                false,
                Container::column().push(file("icon.png")).push(file("logo.svg")),
            ))
            .push(file("Cargo.toml"))
            .push(file("README.md")),
    )
}

fn folder(name: &'static str, expanded: bool, children: Container) -> Collapsible {
    let indicator = |open| if open { "−" } else { "+" };
    let action = move |open| format!("{} {name} folder", if open { "Collapse" } else { "Expand" });
    let expand_icon = Text::new(indicator(expanded))
        .width(px(16))
        .font_size(14.0)
        .text_align(TextAlign::Center)
        .color_role(ColorRole::OnSecondaryContainer)
        .background_role(ColorRole::SecondaryContainer)
        .border_radius_all((3.0, 3.0))
        .selectable(false);
    let expand_icon_target = expand_icon.clone();

    Collapsible::new()
        .expanded(expanded)
        .display(Display::Flex)
        .flex_direction(FlexDirection::Column)
        .push(
            CollapsibleTitle::new()
                .accessibility_label(&action(expanded))
                .display(Display::Flex)
                .align_items(AlignItems::Center)
                .column_gap(px(6))
                .width(pct(100))
                .padding_vertical(px(5))
                .push(&expand_icon)
                .push(Text::new(name).font_weight(FontWeight::SEMIBOLD).selectable(false))
                .on_click(move |event| {
                    if matches!(event.trigger, ClickTrigger::Pointer { .. })
                        && event.click_count() % 2 == 1
                        && event.target() != expand_icon_target
                    {
                        event.prevent_default();
                        event.current_target().focus_element();
                    }
                }),
        )
        .content(
            children
                .margin(px(0), px(0), px(0), px(8))
                .border_width(px(0), px(0), px(0), px(1))
                .border_role(ColorRole::OutlineVariant)
                .padding(px(0), px(0), px(0), px(13)),
        )
        .on_toggle(move |event| {
            if event.target() == event.current_target() {
                let opening = !event.collapsed();
                expand_icon.set_text(indicator(opening));
                if let Ok(title) = expand_icon.get_parent() {
                    title.set_accessibility_label(&action(opening));
                }
            }
        })
}
