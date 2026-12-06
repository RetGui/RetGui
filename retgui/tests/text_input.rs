use retgui::drivers::headless::run;
use retgui::elements::{Element, TextArea, TextInput, Window};
use retgui::geometry::{Point, Size};
use retgui::style::{AlignItems, JustifyContent};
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
            .align_items(AlignItems::Center)
            .push(input.clone());
        test.open(&window, Size::new(800.0, 600.0));
        test.click(&input);
        test.type_text(&window, "A");
        let height = input.get_computed_box_transformed().content_rectangle().height;
        test.type_text(&window, " long\r\n line\n of\r text\u{2028} that exceeds\u{2029} the input width");
        assert_eq!(input.get_text(), "A long line of text that exceeds the input width");
        assert_eq!(input.get_computed_box_transformed().content_rectangle().height, height);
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
                (content_box.x + 58.0) as f64,
                (content_box.y + content_box.height / 2.0) as f64,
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
            .justify_content(JustifyContent::Center)
            .align_items(AlignItems::Center)
            .width(pct(100))
            .height(pct(100))
            .push(text_input.clone());

        test.open(&window, Size::new(800.0, 600.0));
        let content_box = text_input.get_computed_box_transformed().content_rectangle();
        let text_y = (content_box.y + content_box.height / 2.0) as f64;
        test.pointer_move(&window, Point::new((content_box.x + 43.0) as f64, text_y));
        test.pointer_down(&window);
        test.pointer_move(&window, Point::new((content_box.x + 58.0) as f64, text_y));
        test.pointer_up(&window);

        test_utils::check_snapshot(test_utils::screenshot_rgb(test, &window), "text_input_select_ll.png");
    });
}
