use retgui::RendererType;
use retgui::drivers::headless::run;
use retgui::geometry::Size;
use retgui::theme::MaterialTheme;

use super::*;

fn named_control(root: &DynElement, role: Role, name: &str) -> Option<DynElement> {
    if root.get_accessibility_role() == role && root.get_accessible_name() == name {
        return Some(root.clone());
    }
    root.get_children()
        .iter()
        .find_map(|child| named_control(child, role, name))
}

#[test]
fn switch_stays_at_top_right_when_scrolling_navigating_and_resizing() -> Result<(), &'static str> {
    let mut result = Ok(());
    run("gallery_theme_switch", |app| {
        let studio = ThemeStudio::new();
        let first = GalleryExample::new("Theme studio", studio.showcase());
        let scroller = first.section.clone();
        let second = GalleryExample::new("Text Input", text_input());
        let second_page = second.section.clone();
        let window = Window::new_with_renderer("Gallery test", RendererType::VelloCPU)
            .push(gallery_layout(&studio, Vec::from([first, second])));
        app.open(&window, Size::new(900.0, 650.0));
        let root = window.as_dyn_element();
        let switch = named_control(&root, Role::Button, "Switch between light and dark themes").unwrap();
        let input_page = named_control(&root, Role::Button, "Text Input").unwrap();
        app.click(&named_control(&root, Role::Button, "Open companion window").unwrap());
        for name in ["Palette", "Corners", "Type scale"] {
            let menu = named_control(&root, Role::ComboBox, name).unwrap();
            app.click(&menu);
            app.click(&menu.get_children()[1]);
        }
        let bounds = || switch.get_computed_box_transformed().border_rectangle();
        let start = bounds();
        let light = MaterialTheme::global();
        if light.color_scheme.primary == MaterialTheme::light().color_scheme.primary
            || light.shapes.medium.top_left != 0.0
            || light.typography.body_large.font_size <= 16.0
        {
            result = Err("the palette, shape and type pickers must update the live theme");
            return;
        }
        scroller.set_scroll_to_bottom();
        app.drive();
        if scroller.get_scroll_state().scroll_y() <= 0.0 || bounds() != start {
            result = Err("scrolling the specimens must leave the switch in place");
            return;
        }
        app.click(&switch);
        if MaterialTheme::global().color_scheme == light.color_scheme {
            result = Err("clicking the header switch must change the global palette");
            return;
        }
        app.click(&input_page);
        app.resize(&window, 480, 360);
        let narrow = bounds();
        if !second_page.with(|e| e.is_visible())
            || narrow.top() != start.top()
            || (900.0 - start.right() - (480.0 - narrow.right())).abs() > 1.0
        {
            result = Err("the next page must keep the switch anchored to the same top and right insets");
            return;
        }
        app.click(&switch);
        if MaterialTheme::global() != light {
            result = Err("switching back from another page must preserve the customized palette, type and shapes");
        }
    });
    result
}
