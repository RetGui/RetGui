//! Stores one or more elements.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use craft_renderer::RenderList;

use craft_resource_manager::ResourceManager;

use crate::elements::element_data::ElementData;
use crate::elements::internal_helpers::{
    apply_generic_container_layout, draw_generic_container, push_child_to_element,
};
use crate::elements::traits::clone_element;
use crate::elements::{AsElement, DynElement, Element, ElementInternals, scrollable};
use crate::events::EventKind;
use crate::layout::GummyTree;
use crate::style::{Display, FlexDirection};
use crate::text::text_context::TextContext;

/// Stacks children vertically using [block layout](Display::Block) by default.
/// Use [`Container::row`] or [`Container::column`] for flex alignment and gaps.
///
/// If overflow is set to scroll, it will become scrollable.
#[derive(Clone)]
pub struct Container {
    pub(crate) inner: Rc<RefCell<ContainerInner>>,
}

/// Holds a non-owning reference to a [`Container`] element.
#[derive(Clone, Debug)]
pub struct WeakContainer {
    inner: Weak<RefCell<ContainerInner>>,
}

impl WeakContainer {
    /// Attempts to upgrade to a [`Container`] element.
    ///
    /// Returns `None` if the element has already been dropped.
    pub fn upgrade(&self) -> Option<Container> {
        self.inner.upgrade().map(|inner| Container { inner })
    }
}

#[derive(Clone)]
pub(crate) struct ContainerInner {
    element_data: ElementData,
}

impl Default for Container {
    fn default() -> Self {
        Self::new()
    }
}

impl Element for Container {}

impl Drop for ContainerInner {
    fn drop(&mut self) {
        ElementInternals::drop(self)
    }
}

impl AsElement for Container {
    fn with<R>(&self, callback: impl FnOnce(&dyn ElementInternals) -> R) -> R {
        callback(&*self.inner.borrow())
    }

    fn with_mut<R>(&self, callback: impl FnOnce(&mut dyn ElementInternals) -> R) -> R {
        callback(&mut *self.inner.borrow_mut())
    }
}

impl crate::elements::ElementData for ContainerInner {
    fn element_data(&self) -> &ElementData {
        &self.element_data
    }

    fn element_data_mut(&mut self) -> &mut ElementData {
        &mut self.element_data
    }
}

impl ElementInternals for ContainerInner {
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
        scrollable::handle_scroll_logic(self, event);
    }

    fn push(&mut self, child: DynElement) {
        push_child_to_element(self, child.inner);
    }
}

impl Container {
    /// Creates a new [`WeakContainer`] reference to this element.
    pub fn downgrade(&self) -> WeakContainer {
        WeakContainer {
            inner: Rc::downgrade(&self.inner),
        }
    }

    /// Creates an empty block container.
    pub fn new() -> Self {
        Self::with_layout(None)
    }

    /// Creates a flex container that arranges children horizontally.
    pub fn row() -> Self {
        Self::with_layout(Some(FlexDirection::Row))
    }

    /// Creates a flex container that arranges children vertically.
    pub fn column() -> Self {
        Self::with_layout(Some(FlexDirection::Column))
    }

    fn with_layout(flex_direction: Option<FlexDirection>) -> Self {
        let inner = Rc::new_cyclic(|me: &Weak<RefCell<ContainerInner>>| {
            let mut element_data = ElementData::new(me.clone(), true);
            if let Some(direction) = flex_direction {
                element_data.style.set_display(Display::Flex);
                element_data.style.set_flex_direction(direction);
            } else {
                element_data.style.set_display(Display::Block);
            }
            element_data.create_layout_node(None);
            RefCell::new(ContainerInner { element_data })
        });
        Self { inner }
    }
}
