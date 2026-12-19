use retgui::elements::{Container, Window};
use retgui::style::{FlexDirection, Overflow};
use retgui::{RetGuiOptions, pct, px, retgui_main};
use retgui_builder::ElementBuilder;
use theme_studio::ThemeStudio;

fn main() {
    let studio = ThemeStudio::new();
    Window::new("RetGui Theme Studio")
        .flex_direction(FlexDirection::Column)
        .push(studio.header("RetGui Theme Studio"))
        .push(
            Container::new()
                .flex_direction(FlexDirection::Column)
                .width(pct(100))
                .flex_grow(1.0)
                .min_height(px(0))
                .padding_all(px(24))
                .overflow(Overflow::Clip, Overflow::Scroll)
                .push(studio.showcase()),
        );
    retgui_main(RetGuiOptions::basic("Theme Studio"));
}
