use retgui::drivers::headless::{HeadlessApp, run};
use retgui::elements::{AsElement, Element, TextArea, TextInput, Window};
use retgui::geometry::{Point, Size};
use retgui::style::{AlignItems, Display, JustifyContent};
use retgui::{RendererType, pct, px};

use retgui_builder::ElementBuilder;

use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{Key, KeyCode, KeyLocation, ModifiersState, NamedKey, PhysicalKey};

#[cfg(test)]
mod test_utils;

#[test]
fn type_hello() {
    run("text_input_hello_test", |test| {
        let text_input = TextInput::new("").font_size(32.0).width(px(300));
        let window = Window::new_with_renderer("Text input", RendererType::VelloCPU)
            .display(Display::Flex)
            .justify_content(JustifyContent::Center)
            .align_items(AlignItems::Center)
            .width(pct(100))
            .height(pct(100))
            .push(text_input.clone());

        test.open(&window, Size::new(800.0, 600.0));
        test.click(&text_input);
        test.type_text(&window, "Hello");

        assert_eq!(text_input.get_text(), "Hello");
        test_utils::check_snapshot(test_utils::screenshot_rgb(test, &window), "text_input_hello.png");
    });
}

#[test]
fn single_line_input_strips_newlines_and_does_not_wrap() {
    run("single_line_input", |test| {
        let input = TextInput::new("a\r\u{2028}b\nc\r\n\u{2029}d").width(px(60));
        assert_eq!(input.get_text(), "abcd");
        input.set_text("one\r\n\u{2028}\u{2029}two");
        assert_eq!(input.get_text(), "onetwo");
        input.set_text("");
        let window = Window::new_with_renderer("Single line", RendererType::VelloCPU)
            .display(Display::Flex)
            .align_items(AlignItems::Center)
            .push(input.clone());
        test.open(&window, Size::new(800.0, 600.0));
        test.click(&input);
        test.type_text(&window, "A");
        let height = input.get_computed_box_transformed().content_rectangle().height();
        test.type_text(&window, " long\r\n line\n of\r text\u{2028} that exceeds\u{2029} the input width");
        assert_eq!(input.get_text(), "A long line of text that exceeds the input width");
        assert_eq!(
            input.get_computed_box_transformed().content_rectangle().height(),
            height
        );
    });
}

#[test]
fn overflowing_input_keeps_the_caret_visible_and_clicks_the_visible_text() {
    run("single_line_caret_scroll", |test| {
        let input = TextInput::new("").font_size(20.0).width(px(100));
        input.with_mut(|element| element.set_cursor_brush(Some(retgui::Brush::Color(retgui::rgb(255, 0, 255)))));
        let window = Window::new_with_renderer("Caret scrolling", RendererType::VelloCPU)
            .display(Display::Flex)
            .align_items(AlignItems::Center)
            .push(input.clone());
        test.open(&window, Size::new(240.0, 100.0));
        input.with_mut(|element| element.focus());
        test.drive();

        let content = input.get_computed_box_transformed().content_rectangle();
        let midpoint = content.x() + content.width() / 2.0;
        let caret_x = |test: &HeadlessApp| {
            test_utils::screenshot_rgb(test, &window)
                .enumerate_pixels()
                .find(|(_, _, pixel)| {
                    let [r, g, b] = pixel.0;
                    r.saturating_sub(g) > 32 && b.saturating_sub(g) > 32
                })
                .map(|(x, _, _)| x as f32)
                .expect("the caret should be visible inside the input")
        };
        let press = |test: &mut HeadlessApp, key: NamedKey, code| {
            let key = Key::Named(key);
            test.keyboard_input(
                &window,
                KeyEvent {
                    physical_key: PhysicalKey::Code(code),
                    logical_key: key.clone(),
                    text: None,
                    location: KeyLocation::Standard,
                    state: ElementState::Pressed,
                    repeat: false,
                    text_with_all_modifiers: None,
                    key_without_modifiers: key,
                },
            );
        };

        let text = "MMMMMMMMMMMMMMMMMMMMiiiiiiiiiiiiiiiiiiii";
        assert!(caret_x(test) < midpoint, "empty input should show its caret at the start");
        test.type_text(&window, text);
        assert!(caret_x(test) > midpoint, "typing should reveal the end of the line");
        let end_image = test_utils::screenshot_rgb(test, &window);
        press(test, NamedKey::Home, KeyCode::Home);
        assert!(caret_x(test) < midpoint, "Home should reveal the start");
        let home_image = test_utils::screenshot_rgb(test, &window);
        let center_column = midpoint as u32;
        let center_glyphs_changed = (content.top() as u32..content.bottom() as u32).any(|y| {
            (center_column - 5..center_column + 5).any(|x| end_image.get_pixel(x, y) != home_image.get_pixel(x, y))
        });
        assert!(center_glyphs_changed, "the visible glyphs should switch from the suffix to the prefix");
        press(test, NamedKey::End, KeyCode::End);
        assert!(caret_x(test) > midpoint, "End should reveal the end again");

        test.pointer_move(
            &window,
            Point::new(midpoint as f64, (content.y() + content.height() / 2.0) as f64),
        );
        test.pointer_down(&window);
        test.pointer_up(&window);
        test.type_text(&window, "|");
        let edited = input.get_text();
        let index = edited.find('|').expect("click should place an insertion point");
        assert!(index > text.len() / 2 && index < text.len(), "click should edit the visible suffix: {edited}");

        input.set_text("A");
        test.drive();
        assert!(caret_x(test) < midpoint, "replacing the text with a short value should reset scrolling");
    });
}

#[test]
fn text_area_emits_text_input_changed() {
    use std::cell::RefCell;
    use std::rc::Rc;

    run("text_area_changed", |test| {
        let area = TextArea::new("").width(px(300));
        let values = Rc::new(RefCell::new(Vec::new()));
        let received = Rc::clone(&values);
        area.add_text_input_changed_listener(move |event| received.borrow_mut().push(event.value.clone()));
        let window = Window::new_with_renderer("Text area", RendererType::VelloCPU).push(area.clone());
        test.open(&window, Size::new(800.0, 600.0));
        test.click(&area);
        let text = "Hello\nworld\u{2028}line\u{2029}paragraph";
        test.type_text(&window, text);

        assert_eq!(area.get_text(), text);
        assert_eq!(values.borrow().as_slice(), &[text]);
    });
}

#[test]
fn undo_redo_forward_delete_after_moving_left() {
    run("text_input_delete_history", |test| {
        let input = TextInput::new("").width(px(300));
        let window = Window::new_with_renderer("Delete history", RendererType::VelloCPU).push(input.clone());
        test.open(&window, Size::new(800.0, 600.0));
        test.click(&input);
        let mut press = |key: Key, code: KeyCode, modifiers: ModifiersState| {
            test.modifiers_changed(&window, modifiers);
            for state in [ElementState::Pressed, ElementState::Released] {
                test.keyboard_input(
                    &window,
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        logical_key: key.clone(),
                        text: None,
                        location: KeyLocation::Standard,
                        state,
                        repeat: false,
                        text_with_all_modifiers: None,
                        key_without_modifiers: key.clone(),
                    },
                );
            }
        };
        for (letter, code) in [("a", KeyCode::KeyA), ("b", KeyCode::KeyB), ("c", KeyCode::KeyC)] {
            press(Key::Character(letter.into()), code, ModifiersState::empty());
        }
        assert_eq!(input.get_text(), "abc");

        press(Key::Named(NamedKey::Enter), KeyCode::Enter, ModifiersState::empty());
        assert_eq!(input.get_text(), "abc");

        press(
            Key::Named(NamedKey::ArrowLeft),
            KeyCode::ArrowLeft,
            ModifiersState::empty(),
        );
        press(Key::Named(NamedKey::Delete), KeyCode::Delete, ModifiersState::empty());
        assert_eq!(input.get_text(), "ab", "Delete should remove c");

        let action = if cfg!(target_os = "macos") {
            ModifiersState::META
        } else {
            ModifiersState::CONTROL
        };
        press(Key::Character("z".into()), KeyCode::KeyZ, action);
        assert_eq!(input.get_text(), "abc", "undo should restore c");
        press(
            Key::Character("z".into()),
            KeyCode::KeyZ,
            action | ModifiersState::SHIFT,
        );
        assert_eq!(input.get_text(), "ab", "redo should remove c again");
    });
}

#[test]
fn set_cursor_after_ll() {
    run("text_input_set_cursor_after_ll_test", |test| {
        let text_input = TextInput::new("Hello").font_size(32.0).width(px(300));
        let window = Window::new_with_renderer("Text input cursor", RendererType::VelloCPU)
            .display(Display::Flex)
            .justify_content(JustifyContent::Center)
            .align_items(AlignItems::Center)
            .width(pct(100))
            .height(pct(100))
            .push(text_input.clone());

        test.open(&window, Size::new(800.0, 600.0));
        let content_box = text_input.get_computed_box_transformed().content_rectangle();
        test.pointer_move(
            &window,
            Point::new(
                (content_box.x() + 58.0) as f64,
                (content_box.y() + content_box.height() / 2.0) as f64,
            ),
        );
        test.pointer_down(&window);
        test.pointer_up(&window);

        test_utils::check_snapshot(
            test_utils::screenshot_rgb(test, &window),
            "text_input_cursor_after_ll.png",
        );
    });
}

#[test]
fn select_ll() {
    run("text_input_select_ll_test", |test| {
        let text_input = TextInput::new("Hello").font_size(32.0).width(px(300));
        let window = Window::new_with_renderer("Text input selection", RendererType::VelloCPU)
            .display(Display::Flex)
            .justify_content(JustifyContent::Center)
            .align_items(AlignItems::Center)
            .width(pct(100))
            .height(pct(100))
            .push(text_input.clone());

        test.open(&window, Size::new(800.0, 600.0));
        let content_box = text_input.get_computed_box_transformed().content_rectangle();
        let text_y = (content_box.y() + content_box.height() / 2.0) as f64;
        test.pointer_move(&window, Point::new((content_box.x() + 43.0) as f64, text_y));
        test.pointer_down(&window);
        test.pointer_move(&window, Point::new((content_box.x() + 58.0) as f64, text_y));
        test.pointer_up(&window);

        test_utils::check_snapshot(test_utils::screenshot_rgb(test, &window), "text_input_select_ll.png");
    });
}
