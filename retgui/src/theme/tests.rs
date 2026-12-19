use super::*;
use crate::elements::{AsElement, Button, Container, Element, Text, TextInput};
use crate::{Brush, Color, rgb};

#[test]
fn global_edits_reach_existing_and_new_widgets() -> Result<(), &'static str> {
    let root = Container::new();
    let light = MaterialTheme::light();
    let mut dark = MaterialTheme::dark();
    dark.typography.label_large.letter_spacing = 2.5;
    dark.shapes.large = RoundedCornerShape::all(7.0);
    let group = Container::new();
    let button = Button::new();
    let label = Text::new("Send");
    label.set_font_size(21.0);
    button.push_child(&label);
    group.push_child(&button);
    root.push_child(&group);
    MaterialTheme::set_global(light.clone());
    MaterialTheme::update_global(|theme| *theme = dark.clone());
    let late = TextInput::new("Subject");
    group.push_child(&late);
    if MaterialTheme::global().as_ref() != &dark
        || late.with(|e| e.text_style().unwrap().text_brush.clone()) != Brush::Color(dark.color_scheme.on_surface)
    {
        return Err("new widgets must resolve the global theme");
    }
    let resolved = label.with(|e| e.text_style().unwrap().clone());
    if resolved.font_size != 21.0
        || resolved.letter_spacing != 2.5
        || resolved.text_brush != Brush::Color(dark.color_scheme.on_primary)
    {
        return Err("a button label must combine local font size with the themed label style and content color");
    }
    if button.with(|e| e.style().get_border_radius()) != [(7.0, 7.0); 4] {
        return Err("the button must use the custom shape");
    }
    label.set_color(Color::WHITE);
    MaterialTheme::set_global(light.clone());
    if button.with(|e| e.style().get_background_brush()) != Brush::Color(light.color_scheme.primary) {
        return Err("replacing the global theme must update existing buttons");
    }
    root.remove_child(group.as_dyn_element()).unwrap();
    let detached = label.with(|e| e.text_style().unwrap().clone());
    if detached.letter_spacing != light.typography.label_large.letter_spacing
        || detached.text_brush != Brush::Color(Color::WHITE)
        || detached.font_size != 21.0
    {
        return Err("detaching a subtree must preserve its global and local styles");
    }
    MaterialTheme::set_global(dark.clone());
    root.push_child(&group);
    button.set_background_color(rgb(1, 2, 3));
    MaterialTheme::set_global(light);
    if button.with(|e| e.style().get_background_brush()) != Brush::Color(rgb(1, 2, 3)) {
        return Err("explicit paint must survive reattachment and theme changes");
    }
    Ok(())
}

#[cfg(feature = "integration_tests")]
#[test]
fn system_theme_switch_repaints_and_remeasures_mounted_widgets() -> Result<(), &'static str> {
    use crate::RendererType;
    use crate::drivers::headless::run;
    use crate::elements::Window;
    use crate::geometry::Size;
    use winit::window::Theme;

    let mut result = Ok(());
    run("theme_switch", |test| {
        let window = Window::new_with_renderer("Theme", RendererType::VelloCPU);
        let mut dark = MaterialTheme::dark();
        dark.color_scheme.surface = rgb(16, 27, 38);
        dark.typography.title_large.font_size = 32.0;
        dark.typography.title_large.line_height = 48.0;
        let label = Text::new("Inbox");
        label.set_typography_role(TypographyRole::TitleLarge);
        window.push_child(&label);
        MaterialTheme::follow_system(MaterialTheme::light(), dark);
        test.open(&window, Size::new(240.0, 100.0));
        let second = Window::new_with_renderer("Second", RendererType::VelloCPU);
        test.open(&second, Size::new(160.0, 80.0));
        let initial_width = label.get_computed_box_transformed().content_rectangle().width();
        label.with_mut(|_| global::system_changed(Theme::Dark));
        test.drive();
        let shot = test.screenshot(&window);
        if !shot.pixels.ends_with(&[16, 27, 38, 255]) || !test.screenshot(&second).pixels.ends_with(&[16, 27, 38, 255])
        {
            result = Err("a global theme change must repaint both window surfaces");
        } else if label.get_computed_box_transformed().content_rectangle().width() <= initial_width {
            result = Err("a type scale change must remeasure mounted text");
        }
    });
    result
}
