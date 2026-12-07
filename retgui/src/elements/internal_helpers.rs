use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use retgui_renderer::RenderList;

use retgui_resource_manager::ResourceManager;

use crate::app::GUMMY_TREE;
use crate::elements::element_data::ElementData;
use crate::elements::{DynElement, ElementInternals};
use crate::layout::GummyTree;
use crate::text::text_context::TextContext;

/// A helper to push children.
pub fn push_child_to_element(parent: &mut dyn ElementInternals, child: Rc<RefCell<dyn ElementInternals>>) {
    let layout_parent = parent.element_data().layout.gummy_node_id();
    push_child_with_layout_parent(parent, child, layout_parent);
}

pub(crate) fn push_child_with_layout_parent(
    parent: &mut dyn ElementInternals,
    child: Rc<RefCell<dyn ElementInternals>>,
    layout_parent: gummy::NodeId,
) {
    {
        let parent_data = parent.element_data();
        let mut child = child.borrow_mut();
        let owner = parent_data.window.as_ref().filter(|window| window.strong_count() > 0);
        let child_data = child.element_data_mut();
        child_data.parent = Some(parent_data.me.clone());
        if child_data.window.as_ref().map(Weak::as_ptr) != owner.map(Weak::as_ptr) {
            if child_data.window.take().is_some() {
                child.on_removed_from_window();
            }
            if let Some(owner) = owner {
                child.element_data_mut().window = Some(owner.clone());
                child.on_added_to_window();
            }
        }
        child.set_scale_factor(parent_data.applied_scale_factor);
    }
    parent.element_data_mut().children.push(DynElement::new(child.clone()));

    // Add the children's gummy node.
    GUMMY_TREE.with_borrow_mut(|gummy_tree| {
        let child_id = child.borrow().element_data().layout.gummy_node_id;
        if let Some(child_id) = child_id {
            gummy_tree.add_child(layout_parent, child_id);
        }
        child.borrow_mut().on_post_add_layout_tree(gummy_tree);
    });

    {
        let data = parent.element_data();
        if let Some((parent_node, root)) = data.access_key.zip(data.access_root) {
            crate::accessibility::reparent_subtree(
                &mut *child.borrow_mut(),
                &data.access_tree,
                parent_node,
                root,
                data.access_scale_factor,
            );
        }
    }
    parent.request_window_redraw();
}

pub fn apply_generic_container_layout(
    element: &mut dyn ElementInternals,
    gummy_tree: &mut GummyTree,
    z_index: &mut u32,
    scale_factor: f64,
) {
    let node = element.element_data_mut().layout.gummy_node_id.unwrap();
    let layout = gummy_tree.get_layout(node);
    let has_new_layout = gummy_tree.has_new_layout(node);

    element.element_data_mut().layout.has_new_layout = has_new_layout;
    if has_new_layout {
        element.resolve_box(layout, z_index);
        element.apply_borders(scale_factor);
        // For scroll changes from gummy;
        element.element_data_mut().apply_scroll(layout);
    }

    // For manual scroll updates.
    if !has_new_layout && element.element_data_mut().layout.scroll_state.is_new() {
        element.element_data_mut().apply_scroll(layout);
        element.element_data_mut().layout.scroll_state.mark_old();
    }

    if has_new_layout {
        gummy_tree.mark_seen(node);
    }
}

pub fn apply_generic_container_layout_non_dom(
    element: &mut ElementData,
    gummy_tree: &mut GummyTree,
    z_index: &mut u32,
    scale_factor: f64,
) {
    let node = element.layout.gummy_node_id.unwrap();
    let layout = gummy_tree.get_layout(node);
    let has_new_layout = gummy_tree.has_new_layout(node);

    element.layout.has_new_layout = has_new_layout;
    if has_new_layout {
        element.layout.resolve_box(layout, z_index);
        element.apply_borders(scale_factor);
        // For scroll changes from gummy;
        element.apply_scroll(layout);
    }

    // For manual scroll updates.
    if !has_new_layout && element.layout.scroll_state.is_new() {
        element.apply_scroll(layout);
        element.layout.scroll_state.mark_old();
    }

    if has_new_layout {
        gummy_tree.mark_seen(node);
    }
}

pub fn apply_generic_leaf_layout(
    element: &mut dyn ElementInternals,
    gummy_tree: &mut GummyTree,
    z_index: &mut u32,
    scale_factor: f64,
) {
    let node = element.element_data_mut().layout.gummy_node_id.unwrap();
    let layout = gummy_tree.get_layout(node);
    let has_new_layout = gummy_tree.has_new_layout(node);

    element.element_data_mut().layout.has_new_layout = has_new_layout;
    if has_new_layout {
        element.resolve_box(layout, z_index);
        element.apply_borders(scale_factor);
    }

    if has_new_layout {
        gummy_tree.mark_seen(node);
    }
}

pub fn draw_generic_container(
    element: &mut dyn ElementInternals,
    render_list: &mut RenderList,
    resource_manager: Arc<ResourceManager>,
    text_context: &mut TextContext,
    scale_factor: f64,
) {
    if !element.is_visible() {
        return;
    }

    element.maybe_start_overlay(render_list);

    if !element.element_data().layout.box_is_offscreen(render_list, scale_factor) {
        element.add_hit_testable(render_list, true, scale_factor);
        element.draw_borders(render_list, scale_factor);
    }
    element.maybe_start_layer(render_list, scale_factor);
    element.draw_children(render_list, resource_manager.clone(), scale_factor, text_context);
    element.maybe_end_layer(render_list);
    element.draw_scrollbar(render_list, scale_factor);

    element.maybe_end_overlay(render_list);
}
