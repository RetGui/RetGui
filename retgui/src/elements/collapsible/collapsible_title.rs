//! A button that toggles a collapsible.

use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use issho::{AccessEvent, IsshoError, Role};

use retgui_renderer::RenderList;

use retgui_resource_manager::ResourceManager;

use winit::keyboard::KeyCode;

use crate::app::queue_event;
use crate::elements::element_data::ElementData;
use crate::elements::internal_helpers::{apply_generic_container_layout, draw_generic_container, push_child_to_element};
use crate::elements::traits::clone_element;
use crate::elements::{AsElement, DynElement, Element, ElementData as _, ElementInternals};
use crate::events::{ClickEvent, ClickTrigger, EventKind};
use crate::layout::GummyTree;
use crate::fit_content;
use crate::text::text_context::TextContext;

use super::{Collapsible, CollapsibleInner};

/// Toggles the nearest ancestor [`Collapsible`] or [`set_target`](Self::set_target).
#[derive(Clone)]
pub struct CollapsibleTitle {
    pub(crate) inner: Rc<RefCell<CollapsibleTitleInner>>,
}

#[derive(Clone)]
pub(crate) struct CollapsibleTitleInner {
    element_data: ElementData,
    target: Option<Weak<RefCell<CollapsibleInner>>>,
}

impl Default for CollapsibleTitle {
    fn default() -> Self {
        Self::new()
    }
}

impl Element for CollapsibleTitle {}

impl Drop for CollapsibleTitleInner {
    fn drop(&mut self) {
        ElementInternals::drop(self)
    }
}

impl AsElement for CollapsibleTitle {
    fn with<R>(&self, callback: impl FnOnce(&dyn ElementInternals) -> R) -> R {
        callback(&*self.inner.borrow())
    }

    fn with_mut<R>(&self, callback: impl FnOnce(&mut dyn ElementInternals) -> R) -> R {
        callback(&mut *self.inner.borrow_mut())
    }
}

impl crate::elements::ElementData for CollapsibleTitleInner {
    fn element_data(&self) -> &ElementData {
        &self.element_data
    }

    fn element_data_mut(&mut self) -> &mut ElementData {
        &mut self.element_data
    }
}

impl ElementInternals for CollapsibleTitleInner {
    fn deep_clone(&self) -> DynElement {
        DynElement::new(clone_element::<Self, _>(self, |_, _| None))
    }

    fn apply_layout(
        &mut self,
        gummy_tree: &mut GummyTree,
        z_index: &mut u32,
        _text_context: &mut TextContext,
        scale_factor: f64,
    ) {
        apply_generic_container_layout(self, gummy_tree, z_index, scale_factor);
    }

    fn draw(
        &mut self,
        render_list: &mut RenderList,
        resource_manager: Arc<ResourceManager>,
        scale_factor: f64,
        text_context: &mut TextContext,
    ) {
        draw_generic_container(self, render_list, resource_manager, text_context, scale_factor);
    }

    fn on_event(&mut self, event: &mut EventKind, _text_context: &mut TextContext) {
        let activate = match event {
            EventKind::Click(_) => {
                self.focus();
                true
            }
            EventKind::KeyDown(key) => {
                !key.repeat
                    && matches!(key.code, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space)
                    && self.is_focused()
            }
            _ => false,
        };
        if activate {
            self.toggle();
        }
    }

    fn push(&mut self, child: DynElement) {
        push_child_to_element(self, child.inner);
    }

    fn on_access_event(&mut self, event: AccessEvent) -> Result<(), IsshoError> {
        match event {
            AccessEvent::Invoke => {
                queue_event(EventKind::Click(ClickEvent::new(self.to_dyn_element(), ClickTrigger::Accessibility)));
            }
            AccessEvent::Expand | AccessEvent::Collapse => {
                if let Some(target) = self.resolve_target() {
                    target.inner.borrow_mut().on_access_event(event)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl CollapsibleTitleInner {
    fn toggle(&self) {
        if let Some(target) = self.resolve_target()
            && let Some(collapsible) = (&mut *target.inner.borrow_mut() as &mut dyn Any).downcast_mut::<CollapsibleInner>()
        {
            collapsible.toggle();
        }
    }

    fn resolve_target(&self) -> Option<DynElement> {
        if let Some(target) = &self.target {
            let panel = target.upgrade().filter(|panel| panel.borrow().has_window())?;
            return Some(DynElement::new(panel));
        }

        std::iter::successors(self.parent(), |node| node.borrow().parent())
            .find(|node| (&*node.borrow() as &dyn Any).is::<CollapsibleInner>())
    }
}

impl CollapsibleTitle {
    pub fn new() -> Self {
        let inner = Rc::new_cyclic(|me: &Weak<RefCell<CollapsibleTitleInner>>| {
            RefCell::new(CollapsibleTitleInner {
                element_data: ElementData::new(me.clone(), true),
                target: None,
            })
        });
        let mut inner_mut = inner.borrow_mut();
        inner_mut.element_data.style.set_width(fit_content());
        inner_mut.element_data.create_layout_node(None);
        inner_mut.element_data.set_accessibility_role(Role::Button);
        drop(inner_mut);
        Self { inner }
    }

    /// Toggles this panel even if it is outside the title's ancestor chain.
    /// The title holds a weak reference and does nothing while the panel is
    /// detached from a window or after it is dropped.
    pub fn set_target(&self, target: &Collapsible) {
        self.inner.borrow_mut().target = Some(Rc::downgrade(&target.inner));
    }

    /// Restores lookup of the nearest enclosing collapsible on each activation.
    pub fn clear_target(&self) {
        self.inner.borrow_mut().target = None;
    }
}
