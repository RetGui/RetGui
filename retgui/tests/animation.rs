use std::time::Duration;

use retgui::drivers::headless::run;
use retgui::elements::{AsElement, Container, Element, Window};
use retgui::geometry::Size;
use retgui::style::{Animation, Display, KeyFrame, Repeat, StyleVariant, TimingFunction};
use retgui::{RendererType, px};

use retgui_builder::ElementBuilder;

#[test]
fn display_none_cancels_animations_in_subtree() {
    run("display_none_cancels_animations_in_subtree", |test| {
        let grandchild = Container::new();
        let child = Container::new().push(grandchild.clone());
        let parent = Container::new().push(child.clone());
        let window = Window::new_with_renderer("Animation", RendererType::Blank).push(parent.clone());
        let subtree = [&parent, &child, &grandchild];
        let read_widths = || subtree.map(|element| element.with(|element| element.style().get_width()));

        test.open(&window, Size::new(200.0, 100.0));

        let manual_width = px(20);
        let animated_width = px(40);
        // Use the same width at both keyframes so the checks do not depend on frame timing.
        let animation = Animation::new(Duration::from_secs(1), Repeat::Forever, TimingFunction::Linear)
            .push(KeyFrame::new(0.0).push(StyleVariant::Width(animated_width)))
            .push(KeyFrame::new(100.0).push(StyleVariant::Width(animated_width)));
        for element in subtree {
            element.set_width(manual_width);
            element.set_animations(vec![animation.clone()]);
        }
        test.frame(&window);
        assert_eq!(
            read_widths(),
            [animated_width; 3],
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
            "animations should stop throughout the hidden subtree"
        );

        parent.set_display(Display::Flex);
        test.frame(&window);
        assert_eq!(
            read_widths(),
            [manual_width; 3],
            "canceled animations should stay canceled when shown again"
        );
    });
}
