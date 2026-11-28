use std::time::Duration;

use retgui::drivers::headless::run;
use retgui::elements::{AsElement, Container, Element, Window};
use retgui::geometry::Size;
use retgui::style::{Animation, Display, KeyFrame, Repeat, StyleVariant, TimingFunction};
use retgui::{RendererType, px};

use retgui_builder::ElementBuilder;

#[test]
fn hidden_subtree_keeps_its_animation_time() {
    run("hidden_subtree_keeps_its_animation_time", |test| {
        let grandchild = Container::new();
        let child = Container::new().push(grandchild.clone());
        let parent = Container::new().push(child.clone());
        let reference = Container::new();
        let window = Window::new_with_renderer("Animation", RendererType::Blank)
            .push(parent.clone())
            .push(reference.clone());
        let subtree = [&parent, &child, &grandchild];
        let read_widths = || subtree.map(|element| element.with(|element| element.style().get_width()));

        test.open(&window, Size::new(200.0, 100.0));

        let manual_width = px(20);
        // A visible sibling samples the same timeline, independent of the frame rate.
        let reference_width = || reference.with(|element| element.style().get_width());
        let animation = Animation::new(Duration::from_secs(1), Repeat::Forever, TimingFunction::Linear)
            .push(KeyFrame::new(0.0).push(StyleVariant::Width(px(0))))
            .push(KeyFrame::new(100.0).push(StyleVariant::Width(px(16))));
        reference.set_animations(vec![animation.clone()]);
        for element in subtree {
            element.set_width(manual_width);
            element.set_animations(vec![animation.clone()]);
        }
        test.frame(&window);
        assert_eq!(
            read_widths(),
            [reference_width(); 3],
            "animations should be active before hiding"
        );

        parent.set_display(Display::None);
        test.frame(&window);
        for element in subtree {
            element.set_width(manual_width);
        }
        test.frame(&window);
        assert_eq!(
            read_widths(),
            [manual_width; 3],
            "hidden animations should not apply styles"
        );

        parent.set_display(Display::Flex);
        test.frame(&window);
        assert_eq!(
            read_widths(),
            [reference_width(); 3],
            "the revealed subtree should match the uninterrupted timeline"
        );
        for element in [parent, child, grandchild, reference] {
            element.set_animations(Vec::new());
        }
    });
}

#[test]
fn animation_can_reveal_its_own_element() {
    run("animation_can_reveal_its_own_element", |test| {
        let element = Container::new().display(Display::None);
        let window = Window::new_with_renderer("Animation", RendererType::Blank).push(element.clone());
        test.open(&window, Size::new(200.0, 100.0));

        let animation = Animation::new(Duration::ZERO, Repeat::Fixed(1), TimingFunction::Linear)
            .push(KeyFrame::new(0.0).push(StyleVariant::Display(Display::None)))
            .push(KeyFrame::new(100.0).push(StyleVariant::Display(Display::Flex)));
        element.set_animations(vec![animation]);
        test.frame(&window);
        assert_eq!(element.with(|element| element.style().get_display()), Display::Flex);
        element.set_animations(Vec::new());
    });
}

#[test]
fn root_window_animation_can_be_set_sampled_and_cleared() {
    run("root_window_animation", |test| {
        let window = Window::new_with_renderer("Animation", RendererType::Blank);
        test.open(&window, Size::new(200.0, 100.0));

        let animation = Animation::new(Duration::ZERO, Repeat::Fixed(1), TimingFunction::Linear)
            .push(KeyFrame::new(0.0).push(StyleVariant::Width(px(20))))
            .push(KeyFrame::new(100.0).push(StyleVariant::Width(px(80))));
        window.set_animations(vec![animation]);
        test.frame(&window);
        assert_eq!(window.with(|root| root.style().get_width()), px(80));

        window.set_animations(Vec::new());
        window.set_width(px(40));
        test.frame(&window);
        assert_eq!(window.with(|root| root.style().get_width()), px(40));
    });
}
