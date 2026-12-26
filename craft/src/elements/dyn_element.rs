//! Stores a generic Element.

use std::cell::{Ref, RefCell};
use std::rc::{Rc, Weak};

use crate::elements::{AsElement, Element, ElementInternals};

#[derive(Clone)]
pub struct DynElement {
    pub(crate) inner: Rc<RefCell<dyn ElementInternals>>,
}

/// Holds a non-owning reference to a [`DynElement`] element.
#[derive(Clone, Debug)]
pub struct WeakDynElement {
    inner: Weak<RefCell<dyn ElementInternals>>,
}

impl WeakDynElement {
    /// Attempts to upgrade to a [`DynElement`] element.
    ///
    /// Returns `None` if the element has already been dropped.
    pub fn upgrade(&self) -> Option<DynElement> {
        self.inner.upgrade().map(DynElement::new)
    }
}

impl<E: Element> PartialEq<E> for DynElement {
    fn eq(&self, other: &E) -> bool {
        Rc::ptr_eq(&self.inner, &other.as_dyn_element().inner)
    }
}

impl Eq for DynElement {}

impl Element for DynElement {
    fn as_dyn_element(&self) -> DynElement {
        self.clone()
    }
}

impl AsElement for DynElement {
    fn with<R>(&self, callback: impl FnOnce(&dyn ElementInternals) -> R) -> R {
        callback(&*self.inner.borrow())
    }

    fn with_mut<R>(&self, callback: impl FnOnce(&mut dyn ElementInternals) -> R) -> R {
        callback(&mut *self.inner.borrow_mut())
    }
}

impl DynElement {
    /// Creates a new [`WeakDynElement`] reference to this element.
    pub fn downgrade(&self) -> WeakDynElement {
        WeakDynElement {
            inner: Rc::downgrade(&self.inner),
        }
    }

    pub(crate) const fn new(inner: Rc<RefCell<dyn ElementInternals>>) -> DynElement {
        Self { inner }
    }

    pub(crate) fn borrow(&self) -> Ref<'_, dyn ElementInternals> {
        self.inner.borrow()
    }
}
