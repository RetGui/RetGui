use std::cell::RefCell;
#[cfg(feature = "audio")]
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

#[cfg(feature = "audio")]
use retgui::elements::Audio;
use retgui::elements::{
    AsElement, Button, Calendar, Checkbox, CheckboxGroup, Collapsible, CollapsibleTitle, Container, Dropdown, DropdownItem,
    DynElement, Element, Image, Radio, RadioGroup, Slider, SliderDirection, Text, TextArea, TextInput, TinyVg, Window,
};
use retgui::events::{ClickTrigger, Event};
use retgui::geometry::Point;
use retgui::style::{
    AlignItems, Animation, BoxShadow, Display, FlexDirection, FontStyle, FontWeight, JustifyContent, KeyFrame,
    Overflow, Position, Repeat, StyleVariant, TextAlign, TimingFunction,
};
use retgui::theme::{ColorRole, ShapeRole};
use retgui::{
    Brush, Color, ColorStop, Gradient, ResourceId, RetGuiOptions, RetGuiRuntime, Role, auto, fit_content, pct, px,
    retgui_main, rgb, rgba,
};

use retgui_builder::{
    CalendarBuilder, CollapsibleBuilder, DropdownBuilder, ElementBuilder, ImageBuilder, RadioBuilder, SliderBuilder, TextBuilder,
};

use serde::Deserialize;

use theming::ThemingDemo;
use util::setup_logging;

mod theming;

#[cfg(all(
    feature = "video",
    any(
        target_arch = "wasm32",
        all(
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64"),
            any(
                all(target_os = "windows", target_env = "msvc"),
                all(target_os = "linux", target_env = "gnu"),
                target_os = "macos"
            )
        )
    )
))]
pub fn video() -> retgui::elements::Video {
    let video = retgui::elements::Video::from_url(
        "https://cdn.jsdelivr.net/gh/bower-media-samples/big-buck-bunny-1080p-30s@bbe70105f55cf103c25b92fe061a2ab28e9dd23a/video.mp4",
    );
    video.set_thumbnail(Some(ResourceId::StaticBytes(include_bytes!(
        "big-buck-bunny-thumbnail.jpg"
    ))));
    video.set_frame_rate(Some(24.0));
    video.set_accessibility_label("Big Buck Bunny video player");
    video
}

pub fn title(str: &str) -> Text {
    Text::h1(str).margin(px(0.0), px(0.0), px(5.0), px(0.0))
}

pub fn animations() -> Text {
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

pub fn text_input() -> Container {
    let container = Container::new();
    let editable = Text::new("Editable text").margin_vertical(px(6.0));
    let single_line = Text::new("TextInput (single line)").margin_vertical(px(6.0));
    let multiline = Text::new("TextArea (multiline)").margin_vertical(px(6.0));

    let text_area = TextArea::new("An element for text input")
        .accessibility_labelled_by(&editable)
        .width(px(200.0))
        .height(px(200.0));
    let sample = "First line\nSecond line\nThird line";
    let submitted_text = Text::new("Press Enter to show the text here.").accessibility_role(Role::Status);

    container
        .push(title("Text Input"))
        .push(editable)
        .push(text_area.clone())
        .push(
            Button::new()
                .padding(px(5.0), px(15.0), px(5.0), px(15.0))
                .border_radius_all((4.0, 4.0))
                .background_role(ColorRole::Primary)
                .push(Text::new("set_text").selectable(false))
                .on_click(move |_| {
                    text_area.set_text("foo");
                }),
        )
        .push(&single_line)
        .push(
            TextInput::new(sample)
                .accessibility_labelled_by(&single_line)
                .width(px(200.0))
                .on_text_input_submitted({
                    let submitted_text = submitted_text.clone();
                    move |event| submitted_text.set_text(&event.value)
                }),
        )
        .push(submitted_text)
        .push(&multiline)
        .push(
            TextArea::new(sample)
                .accessibility_labelled_by(&multiline)
                .width(px(200.0))
                .height(px(96.0))
                .overflow_y(Overflow::Scroll),
        )
}

pub fn dropdown() -> Container {
    let container = Container::new();

    let dropdown = Dropdown::new()
        .accessibility_label("Pet")
        .width(px(100.0))
        .push(DropdownItem::new(Text::new("Cat")))
        .push(DropdownItem::new(Text::new("Dog")))
        .selected_item(0);

    container.min_width(px(200.0)).push(title("Dropdown")).push(dropdown)
}

pub fn text() -> Container {
    let container = Container::new();

    let normal_text = Text::new("Normal Text with a Color").color_role(ColorRole::Primary);
    let bold_text = Text::new("Bold Text").font_weight(FontWeight::BOLD);
    let italic_text = Text::new("Italic Text").font_style(FontStyle::Italic);
    let bold_and_italic_text = Text::new("Bold & Italic Text")
        .font_weight(FontWeight::BOLD)
        .font_style(FontStyle::Italic);

    let underlined_text = Text::new("Underlined Text").underline(Some(2.0), Color::from_rgb8(0, 255, 0), None);

    let left_aligned_text = Text::new("Left").text_align(TextAlign::Left);
    let centered_text = Text::new("Center").text_align(TextAlign::Center);
    let right_aligned_text = Text::new("Right").text_align(TextAlign::Right);

    container
        .push(title("Text"))
        .push(normal_text)
        .push(bold_text)
        .push(italic_text)
        .push(bold_and_italic_text)
        .push(underlined_text)
        .push(left_aligned_text)
        .push(centered_text)
        .push(right_aligned_text)
}

pub fn variable_fonts() -> Container {
    let preview = Text::new(
        "The quick brown fox jumps over the lazy dog.\nABCDEFGHIJKLMNOPQRSTUVWXYZ\nabcdefghijklmnopqrstuvwxyz 0123456789",
    )
    .font_family("Roboto")
    .font_size(36.0)
    .font_weight(FontWeight::NORMAL);
    let weight_label = Text::new("Weight: 400");
    let preview_for_slider = preview.clone();
    let label_for_slider = weight_label.clone();
    let weight = Slider::new(20.0)
        .accessibility_label("Weight")
        .min(100.0)
        .max(900.0)
        .step(1.0)
        .value(400.0)
        .width(px(300.0))
        .height(px(10.0))
        .margin_vertical(px(10.0))
        .on_slider_value_changed(move |event| {
            let weight = event.value.round() as u16;
            preview_for_slider.clone().font_weight(FontWeight(weight));
            label_for_slider.clone().text(&format!("Weight: {weight}"));
        });

    Container::column()
        .row_gap(px(12.0))
        .push(title("Variable Fonts"))
        .push(Text::new(
            "Roboto: drag the slider to explore font weights from 100 to 900.",
        ))
        .push(weight_label)
        .push(weight)
        .push(preview)
}

pub fn tinyvg() -> Container {
    let container = Container::new();

    let tinyvg = TinyVg::new(ResourceId::StaticBytes(include_bytes!("tiger.tvg")))
        .accessibility_label("An orange and black tiger with bright green eyes bares its long fangs.")
        .width(px(250.0))
        .height(px(250.0));

    container.push(title("TinyVG")).push(tinyvg)
}

pub fn images() -> Container {
    let container = Container::new();

    let image = Image::new(ResourceId::StaticBytes(include_bytes!("assets/fjord.jpg")))
        .accessibility_label("A deep blue fjord winds between steep cliffs. Hikers gather on a rocky ledge in the foreground.")
        .width(px(300.0))
        .height(px(200.0));

    container.push(title("Image")).push(image)
}

#[derive(Deserialize)]
struct WeatherResponse {
    current: CurrentWeather,
}

#[derive(Deserialize)]
struct CurrentWeather {
    time: String,
    temperature_2m: f64,
    apparent_temperature: f64,
    relative_humidity_2m: u8,
    weather_code: u8,
    wind_speed_10m: f64,
}

async fn fetch_amsterdam_weather() -> Result<CurrentWeather, String> {
    let response = reqwest::get(
        "https://api.open-meteo.com/v1/forecast?latitude=52.374&longitude=4.8897&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m&timezone=Europe%2FAmsterdam",
    )
    .await
    .map_err(|error| error.to_string())?
    .error_for_status()
    .map_err(|error| error.to_string())?;

    let weather = response
        .json::<WeatherResponse>()
        .await
        .map_err(|error| error.to_string())?;

    Ok(weather.current)
}

fn weather_description(code: u8) -> &'static str {
    match code {
        0 => "Clear sky",
        1..=3 => "Partly cloudy",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95..=99 => "Thunderstorm",
        _ => "Unknown conditions",
    }
}

pub fn async_weather() -> Container {
    let status = Text::new("Click the button for the current conditions.")
        .accessibility_role(Role::Status)
        .width(fit_content())
        .max_width(px(280.0))
        .font_size(14.0);

    let status_for_handler = status.clone();
    let button = Button::new()
        .padding(px(5.0), px(15.0), px(5.0), px(15.0))
        .border_radius_all((4.0, 4.0))
        .background_role(ColorRole::Primary)
        .push(Text::new("Refresh Weather").selectable(false))
        .on_click(move |event| {
            status_for_handler.clone().text("Loading...");

            let status = status_for_handler.clone();
            RetGuiRuntime::spawn_local(async move {
                match fetch_amsterdam_weather().await {
                    Ok(weather) => {
                        status.text(&format!(
                            "{}\n{:.1} °C (feels like {:.1} °C)\nHumidity: {}%\nWind: {:.1} km/h\nUpdated: {}",
                            weather_description(weather.weather_code),
                            weather.temperature_2m,
                            weather.apparent_temperature,
                            weather.relative_humidity_2m,
                            weather.wind_speed_10m,
                            weather.time,
                        ));
                    }
                    Err(error) => {
                        status.text(&format!("Request failed: {error}"));
                    }
                }
            });

            event.stop_propagation();
        });

    Container::column()
        .row_gap(px(8.0))
        .push(title("Amsterdam Weather"))
        .push(button)
        .push(status)
        .push(Text::new("Weather data by Open-Meteo").font_size(12.0))
}

pub fn gradient() -> Container {
    let container = Container::column();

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

    container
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

pub fn box_shadows() -> Container {
    let container = Container::new();

    let dropshadow_box = Container::new()
        .accessibility_role(Role::Image)
        .accessibility_label("Red rounded rectangle with two soft drop shadows and a light inset shadow")
        .box_shadows(vec![
            BoxShadow::new(false, 0.0, 2.0, 4.0, 0.0, rgba(0, 0, 0, 64)),
            BoxShadow::new(false, 0.0, 8.0, 16.0, 0.0, rgba(0, 0, 0, 76)),
            BoxShadow::new(true, 0.0, 3.0, 6.0, 0.0, rgba(255, 255, 255, 100)),
        ])
        .border_radius_all((8.0, 8.0))
        .padding(px(15), px(30), px(15), px(30))
        .background_color(Color::from_rgb8(255, 0, 0));

    container.push(title("Box Shadows")).push(dropshadow_box)
}

pub fn overlay() -> Container {
    let status = Text::new("Click where the cards overlap").accessibility_role(Role::Status);

    let overlay_status = status.clone();
    let floating_card = Button::new()
        .overlay(true)
        .position(Position::Absolute)
        .inset(px(20.0), auto(), auto(), px(20.0))
        .width(px(150.0))
        .height(px(100.0))
        .padding_all(px(10.0))
        .background_role(ColorRole::Tertiary)
        .push(Text::new("Overlay").selectable(false))
        .on_click(move |event| {
            overlay_status.clone().text("The overlay received the click");
            event.stop_propagation();
        });

    let normal_status = status.clone();
    let normal_card = Button::new()
        .position(Position::Absolute)
        .inset(px(65.0), auto(), auto(), px(90.0))
        .width(px(120.0))
        .height(px(70.0))
        .padding_all(px(10.0))
        .background_role(ColorRole::Primary)
        .push(Text::new("Normal sibling").selectable(false))
        .on_click(move |event| {
            normal_status.clone().text("The normal sibling received the click");
            event.stop_propagation();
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
        .push(status)
}

pub fn multiple_windows() -> Container {
    let container = Container::new();
    let border_radius = (1.0, 1.0);
    let border_width = px(1.0);

    let open_new_window_btn = Button::new()
        .push(Text::new("Open a new window"))
        .padding(px(5.0), px(15.0), px(5.0), px(15.0))
        .border_radius(border_radius, border_radius, border_radius, border_radius)
        .border_role(ColorRole::Outline)
        .border_width(border_width, border_width, border_width, border_width);

    open_new_window_btn.clone().on_click(|_e| {
        Window::new("A new window!").push(Text::new("Hi!").font_size(32.0).font_weight(FontWeight::BOLD));
    });
    container.push(title("Multiple Windows")).push(open_new_window_btn)
}

pub fn sliders() -> Container {
    let container = Container::column();

    let horizontal = Text::new("Horizontal");
    let olive = Text::new("Olive track");
    let vertical = Text::new("Vertical");
    let slider_1 = Slider::new(20.0)
        .accessibility_labelled_by(&horizontal)
        .value(70.0)
        .width(px(100.0))
        .height(px(10.0));

    let br = (0.0, 0.0);
    let slider_2 = Slider::new(14.0)
        .accessibility_labelled_by(&olive)
        .value(20.0)
        .width(px(100.0))
        .height(px(10.0))
        .track_color(Color::from_rgb8(120, 150, 0))
        .border_radius(br, br, br, br)
        .thumb_border_radius(br, br, br, br);

    let slider_3 = Slider::new(20.0)
        .accessibility_labelled_by(&vertical)
        .value(70.0)
        .width(px(10.0))
        .height(px(100.0))
        .direction(SliderDirection::Vertical);

    container
        .row_gap(px(15.0))
        .push(title("Sliders"))
        .push(horizontal)
        .push(slider_1)
        .push(olive)
        .push(slider_2)
        .push(vertical)
        .push(slider_3)
}

pub fn collapsible() -> Container {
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
                .push(Text::new("Output").font_size(14.0).font_weight(FontWeight::SEMIBOLD).color(rgb(18, 85, 155)))
                .push(Text::new("Hello, RetGui!").font_family("monospace")),
        )
        .on_toggle(move |event| {
            action.set_text(if event.collapsed() { "Show output" } else { "Hide output" });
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

pub fn scrollable() -> Container {
    let container = Container::new();

    let scrollable_container = Container::new()
        .accessibility_role(Role::Region)
        .accessibility_label("Scrollable text")
        .overflow_y(Overflow::Scroll) // Enable vertical scrolling.
        .width(px(200.0))
        .max_height(px(150.0))
        .padding(px(5.0), px(15.0), px(5.0), px(15.0))
        .border_radius_all((1.0, 1.0))
        .border_role(ColorRole::Outline)
        .border_width_all(px(1.0))
        .push(Text::new("The Start"))
        .push(Text::new("The Middle").margin(px(50.0), px(0.0), px(250.0), px(0.0)))
        .push(Text::new("The End").padding(px(0.0), px(0.0), px(10.0), px(0.0)));

    container
        .push(title("Scrollable"))
        .push(scrollable_container.clone())
        .push(
            Button::new()
                .background_role(ColorRole::Primary)
                .on_click(move |_e| {
                    scrollable_container.clone().scroll_to_top();
                })
                .push(
                    Text::new("Scroll to the top")
                        .font_size(14.0)
                        .padding(px(3.0), px(5.0), px(3.0), px(5.0)),
                ),
        )
}

pub fn radio_buttons() -> Container {
    let active_color = Rc::new(RefCell::new("red".to_string()));

    let green = Image::new(ResourceId::Url(
        "https://www.iconsdb.com/icons/preview/green/square-xxl.png".to_string(),
    ))
    .decorative(true)
    .border_width_all(px(1))
    .border_color_all(rgba(0, 0, 0, 0));
    Container::column()
        .push(title("Radio Button"))
        .push(
            RadioGroup::new("Pick a color")
                .width(fit_content())
                .max_width(pct(100))
                .display(Display::Flex)
                .flex_direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .push(Radio::new("red", "red", active_color.clone()).push(Text::new("red")))
                .push(
                    Radio::new("green", "green", active_color.clone())
                        .push(green.clone())
                        .hide_radio(),
                )
                .push(Radio::new("blue", "blue", active_color.clone()).push(Text::new("blue")))
                .on_radio_value_changed(move |event| {
                    if event.value.borrow().as_str() == "green" {
                        green.set_border_role(ColorRole::Primary);
                    } else {
                        green.clone().border_color_all(rgba(0, 0, 0, 0));
                    }
                }),
        )
}

pub fn checkbox() -> Container {
    Container::column()
        .push(title("Checkbox"))
        .push(
            CheckboxGroup::new("Select your favorite foods")
                .width(fit_content())
                .on_checkbox_toggled(move |event| {
                    println!("checkbox toggled: {} - {}", event.label, event.status);
                })
                .flex_direction(FlexDirection::Column)
                .gap(px(15.0), px(15.0))
                .push(Checkbox::new("coffee", true).push(Text::new("Coffee").selectable(false)))
                .push(Checkbox::new("tea", false).push(Text::new("Tea").selectable(false)))
                .push(Checkbox::new("红烧肉", false).push(Text::new("红烧肉").selectable(false)))
                .push(Checkbox::new("カツカレー", false).push(Text::new("カツカレー").selectable(false))),
        )
}

#[cfg(feature = "audio")]
pub fn audio() -> Audio {
    #[cfg(target_arch = "wasm32")]
    let path = "examples/gallery/assets/1-11. Mice on Venus.mp3";
    #[cfg(not(target_arch = "wasm32"))]
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/1-11. Mice on Venus.mp3");
    Audio::new(Path::new(path)).accessibility_label("Mice on Venus audio player")
}

struct GalleryExample {
    label: &'static str,
    section: Container,
}

impl GalleryExample {
    fn new(label: &'static str, child: impl AsElement) -> Self {
        let section = Container::column()
            .flex_grow(1.0)
            .width(pct(100))
            .height(pct(100))
            .padding_all(px(32.0))
            .overflow(Overflow::Clip, Overflow::Scroll)
            .push(child);

        Self { label, section }
    }

    fn titled(label: &'static str, child: impl AsElement) -> Self {
        let content = Container::column()
            .row_gap(px(12.0))
            .push(title(label))
            .push(child);

        Self::new(label, content)
    }
}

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

fn gallery_examples(studio: &ThemingDemo) -> Vec<GalleryExample> {
    vec![
        GalleryExample::new("Theming", studio.showcase()),
        GalleryExample::new("Animations", animations()),
        #[cfg(feature = "audio")]
        GalleryExample::titled("Audio", audio()),
        #[cfg(all(
            feature = "video",
            any(
                target_arch = "wasm32",
                all(
                    target_pointer_width = "64",
                    any(target_arch = "x86_64", target_arch = "aarch64"),
                    any(
                        all(target_os = "windows", target_env = "msvc"),
                        all(target_os = "linux", target_env = "gnu"),
                        target_os = "macos"
                    )
                )
            )
        ))]
        GalleryExample::titled("Video", video()),
        GalleryExample::titled("Calendar", Calendar::new().start_year(1950)),
        GalleryExample::new("Text Input", text_input()),
        GalleryExample::new("Dropdown", dropdown()),
        GalleryExample::new("Text", text()),
        GalleryExample::new("Variable Fonts", variable_fonts()),
        GalleryExample::new("TinyVG", tinyvg()),
        GalleryExample::new("Image", images()),
        GalleryExample::new("Gradients", gradient()),
        GalleryExample::new("Box Shadows", box_shadows()),
        GalleryExample::new("Async", async_weather()),
        GalleryExample::new("Overlay", overlay()),
        GalleryExample::new("Sliders", sliders()),
        GalleryExample::new("Radio Buttons", radio_buttons()),
        GalleryExample::new("Checkboxes", checkbox()),
        GalleryExample::titled("Collapsible", collapsible()),
        GalleryExample::new("Scrollable", scrollable()),
        GalleryExample::new("Multiple Windows", multiple_windows()),
    ]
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
    let examples = gallery_examples(&studio);
    gallery_layout(&studio, examples)
}

fn gallery_layout(studio: &ThemingDemo, examples: Vec<GalleryExample>) -> Container {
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
        .push(studio.header("RetGui Gallery"))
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

#[test]
fn gallery_navigation_preserves_block_and_flex_layouts() {
    use retgui::RendererType;
    use retgui::drivers::headless::run;
    use retgui::geometry::Size;

    run("Gallery layout", |test| {
        let lines = text();
        let gradients = gradient();
        let studio = ThemingDemo::new();
        let examples = vec![
            GalleryExample::new("Text", &lines),
            GalleryExample::new("Theming", studio.showcase()),
            GalleryExample::new("Gradients", &gradients),
        ];
        let gallery = gallery_layout(&studio, examples);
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
