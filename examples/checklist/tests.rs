use super::Checklist;
use retgui::RendererType;
use retgui::drivers::headless::run;
use retgui::elements::{DynElement, Element, Window};
use retgui::geometry::Size;
use retgui_builder::ElementBuilder;

fn find_by_id(node: &DynElement, id: &str) -> Option<DynElement> {
    if node.get_id().as_deref() == Some(id) {
        return Some(node.clone());
    }
    node.get_children().iter().find_map(|child| find_by_id(child, id))
}

#[test]
fn adding_and_clearing_tasks_preserves_unchecked_rows() {
    run("Checklist interactions", |app| {
        let window = Window::new_with_renderer("Checklist", RendererType::Blank).push(Checklist::new());
        app.open(&window, Size::new(800.0, 600.0));
        let root = window.get_first_child().unwrap();
        let control = |id| find_by_id(&root, id).unwrap_or_else(|| panic!("Missing {id}"));
        let tasks = control("tasks");
        let seeded = tasks.get_children();
        assert_eq!(seeded.len(), 2);

        app.click(&control("task-input"));
        app.type_text(&window, "Return library books");
        app.click(&control("add-task"));
        let added = tasks.get_children();
        assert_eq!(added.len(), 3);
        assert!(added[..2] == seeded[..]);

        app.click(&added[0]);
        app.click(&control("clear-completed"));
        assert!(tasks.get_children()[..] == added[1..]);
    });
}
