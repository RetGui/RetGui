use std::any::{Any, TypeId, type_name};
use std::cell::RefCell;
use std::rc::Rc;

use retgui::elements::AsElement;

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

pub trait Component<Root: AsElement>: Sized + 'static {
    type Message: 'static;

    fn view(&self) -> Root;

    fn update(&mut self, message: Self::Message);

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
