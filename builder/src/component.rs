use std::any::{Any, TypeId, type_name};
use std::cell::RefCell;
use std::rc::Rc;

use retgui::elements::AsElement;

/// Converts a builder child into its retained root. The builder infers the root
/// and whether the child is a component from the value passed to `push`.
pub trait IntoElement<Root: AsElement, const IS_COMPONENT: bool> {
    fn into_element(self) -> Root;
}

impl<E: AsElement> IntoElement<E, false> for E {
    fn into_element(self) -> E {
        self
    }
}

impl<Root: AsElement, C: Component<Root>> IntoElement<Root, true> for C {
    fn into_element(self) -> Root {
        self.mount()
    }
}

/// A retained component with its own model and message handlers.
///
/// During `view` and `update`, builder listeners that return `Self::Message` capture
/// this instance. A listener delivers its result before the next listener runs.
/// The builder checks non-unit return types against the active component at registration.
/// Keep handles to the nodes that `update` edits. Storing a node that owns one of
/// the component's listeners (or an ancestor of that node) creates a reference cycle.
pub trait Component<Root: AsElement>: Sized + 'static {
    /// The value returned by this component's event handlers.
    type Message: 'static;

    /// Builds the subtree once per mount.
    fn view(&self) -> Root;

    /// Applies a message synchronously with exclusive access to this instance.
    /// Dispatching a listener back into the same instance during its `view` or `update` panics.
    fn update(&mut self, message: Self::Message);

    /// Builds the retained root. Builder `push` does this automatically for component children.
    fn mount(self) -> Root {
        let instance = Rc::new(RefCell::new(self));
        let update: Update<Self::Message> = Box::new({
            let instance = instance.clone();
            move |message| {
                instance
                    .try_borrow_mut()
                    .expect("cannot dispatch a message to a component during its own view or update")
                    .update(message);
            }
        });
        with_component(Rc::new(update), || instance.borrow().view())
    }
}

type Update<M> = Box<dyn Fn(M)>;

// Used only to register listeners. Each listener keeps the typed update function
// it captured, even when another instance uses the same message type.
thread_local! {
    static ACTIVE_COMPONENT: RefCell<Option<Rc<dyn Any>>> = const { RefCell::new(None) };
}

fn with_component<R>(update: Rc<dyn Any>, f: impl FnOnce() -> R) -> R {
    let previous = ACTIVE_COMPONENT.replace(Some(update));
    let _restore = std::mem::DropGuard::new(previous, |previous| {
        ACTIVE_COMPONENT.replace(previous);
    });
    f()
}

pub(crate) fn event_handler<E, M: 'static>(handler: impl Fn(&mut E) -> M + 'static) -> impl Fn(&mut E) + 'static {
    let update = ACTIVE_COMPONENT.with_borrow(|active| active.as_ref()?.clone().downcast::<Update<M>>().ok());
    assert!(
        update.is_some() || TypeId::of::<M>() == TypeId::of::<()>(),
        "a builder handler returning `{}` requires an active component with that Message type",
        type_name::<M>(),
    );
    move |event| {
        if let Some(update) = &update {
            with_component(update.clone(), || update(handler(event)));
        } else {
            handler(event);
        }
    }
}
