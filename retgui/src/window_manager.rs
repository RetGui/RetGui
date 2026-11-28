use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::Duration;

use smallvec::SmallVec;

use winit::window::WindowId;

use crate::app::{App, GUMMY_TREE};
use crate::elements::{ElementData, ElementInternals, Window};
use crate::style::StyleVariant;

pub(crate) struct WindowManager {
    windows: SmallVec<[Window; 4]>,
    animating_elements: Vec<Weak<RefCell<dyn ElementInternals>>>,
}

impl WindowManager {
    pub(crate) fn new() -> Self {
        Self {
            windows: SmallVec::new(),
            animating_elements: Vec::new(),
        }
    }

    pub(crate) fn add_window(&mut self, window: Window) {
        self.windows.push(window);
    }

    pub(crate) fn windows(&self) -> &[Window] {
        &self.windows
    }

    pub(crate) fn clone_windows(&self) -> SmallVec<[Window; 4]> {
        self.windows.clone()
    }

    /// Schedules an element for animation updates. If the window
    pub fn schedule_element_animations(&mut self, element: Weak<RefCell<dyn ElementInternals>>) {
        self.animating_elements.push(element);
    }

    /// Cancel an element for animation updates.
    pub fn cancel_element_animations(&mut self, element: &Weak<RefCell<dyn ElementInternals>>) {
        self.animating_elements
            .retain(|registered_element| !Weak::ptr_eq(registered_element, element));
    }

    pub(crate) fn get_window_by_id(&self, window_id: WindowId) -> Option<Window> {
        for window in &self.windows {
            if let Some(winit_window) = window.winit_window()
                && winit_window.id() == window_id
            {
                return Some(window.clone());
            }
        }
        None
    }

    /// Dirties all gummy nodes and redraws each window.
    pub(crate) fn dirty_and_redraw_all_windows(&mut self, retgui_app: &mut App) {
        if !retgui_app.active {
            return;
        }

        // Create windows that were created during the program run.
        for window_element in &self.windows {
            let id = window_element
                .inner
                .borrow_mut()
                .element_data()
                .layout
                .gummy_node_id
                .unwrap();
            GUMMY_TREE.with_borrow_mut(|gummy_tree| {
                gummy_tree.mark_node_and_leaves_dirty(id);
            });
            window_element.request_redraw();
        }
    }

    pub(crate) fn request_animation_redraws(&self) {
        for animating in &self.animating_elements {
            if let Some(animating) = animating.upgrade() {
                animating.borrow().request_window_redraw();
            }
        }
    }

    pub fn close_window(&mut self, window: &Window) {
        self.windows.retain(|w| {
            let is_target = Rc::ptr_eq(&w.inner, &window.inner);
            if is_target {
                window.inner.borrow_mut().close_internal();
            }

            !is_target
        });
    }

    pub fn len(&self) -> usize {
        self.windows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(crate) fn clear(&mut self) {
        self.windows.clear();
    }

    /// Advances animations belonging to the window being redrawn and returns
    /// whether that window still has active animations.
    pub(crate) fn animation_tick(&mut self, window: &Window, delta: Duration) -> bool {
        let window = Rc::downgrade(&window.inner);
        let mut has_active_animations = false;
        self.animating_elements.retain(|animating| {
            let Some(animating) = animating.upgrade() else {
                return false;
            };

            let mut animating = animating.borrow_mut();
            let belongs_to_window = animating
                .element_data()
                .window
                .as_ref()
                .is_some_and(|owner| Weak::ptr_eq(owner, &window));
            if belongs_to_window {
                if !should_sample_animations(&*animating) {
                    for animation in &mut animating.element_data_mut().animations {
                        animation.tick(delta);
                    }
                    return true;
                }
                animating.animation_tick(delta);
                has_active_animations |= animating
                    .element_data()
                    .animations
                    .iter()
                    .any(|animation| !animation.is_finished());
            }
            true
        });
        has_active_animations
    }
}

fn should_sample_animations(element: &dyn ElementInternals) -> bool {
    let mut parent = element.parent();
    while let Some(ancestor) = parent {
        let ancestor = ancestor.borrow();
        if !ancestor.is_visible() {
            return false;
        }
        parent = ancestor.parent();
    }

    element.is_visible()
        || element
            .element_data()
            .animations
            .iter()
            .flat_map(|animation| &animation.key_frames)
            .flat_map(|frame| frame.styles())
            .any(|style| matches!(style, StyleVariant::Display(_) | StyleVariant::Visible(_)))
}
