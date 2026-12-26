//! Cloning an element creates another strong reference to the same element.
//! Like [`std::rc::Weak`], a weak reference does not keep the element alive.
//! For example, [`Container::downgrade`] creates a [`WeakContainer`].
//! [`WeakContainer::upgrade`] returns a strong reference to the same [`Container`]
//! or `None` after the last strong reference is dropped.
//!
//! A parent holds a strong reference to each child. Removing a child releases
//! only the parent's reference. To avoid a reference cycle, capture a weak
//! reference to the parent in the child's callback.
//!
//! ```
//! use craft::elements::{Button, Container, Element};
//! use craft::style::Display;
//!
//! let panel = Container::new();
//! let dismiss = Button::new();
//! let weak_panel = panel.downgrade();
//! let target = weak_panel.clone();
//! dismiss.add_click_listener(move |_| {
//!     if let Some(panel) = target.upgrade() {
//!         panel.set_display(Display::None);
//!     }
//! });
//! panel.push_child(dismiss);
//!
//! drop(panel);
//! assert!(weak_panel.upgrade().is_none());
//! ```
//!
//! For a weak reference that works across element types, use
//! [`Element::as_dyn_element`] followed by [`DynElement::downgrade`].

pub use crate::elements::audio::{Audio, WeakAudio};
pub use crate::elements::button::{Button, WeakButton};
pub use crate::elements::calendar::{Calendar, WeakCalendar};
pub use crate::elements::checkbox::{Checkbox, WeakCheckbox};
pub use crate::elements::checkboxgroup::{CheckboxGroup, WeakCheckboxGroup};
#[cfg(feature = "code_highlighting")]
pub use crate::elements::codeeditor::{CodeEditor, WeakCodeEditor};
pub use crate::elements::collapsible::collapsible_title::{CollapsibleTitle, WeakCollapsibleTitle};
pub use crate::elements::collapsible::{Collapsible, WeakCollapsible};
pub use crate::elements::container::{Container, WeakContainer};
pub use crate::elements::dropdown::{Dropdown, DropdownItem, WeakDropdown, WeakDropdownItem};
pub use crate::elements::dyn_element::{DynElement, WeakDynElement};
pub use crate::elements::image::{Image, WeakImage};
#[cfg(feature = "markdown")]
pub use crate::elements::markdown::render_markdown;
pub use crate::elements::radio::{Radio, WeakRadio};
pub use crate::elements::radiogroup::{RadioGroup, WeakRadioGroup};
pub use crate::elements::scrollable::{ScrollOptions, ScrollState, ScrollToBox};
pub use crate::elements::slider::{Slider, SliderDirection, WeakSlider};
pub use crate::elements::text::{Text, WeakText};
pub use crate::elements::text_area::{TextArea, TextAreaInner, WeakTextArea};
pub use crate::elements::text_input::{TextInput, TextInputInner, WeakTextInput};
pub use crate::elements::tinyvg::{TinyVg, WeakTinyVg};
pub use crate::elements::traits::{AsElement, Element, ElementData, ElementInternals};
pub use crate::elements::video::{Video, WeakVideo};
pub use crate::elements::window::{WeakWindow, Window};

pub(crate) use crate::elements::element_id_map::ElementIdMap;
pub(crate) use crate::elements::radio::RadioInner;
pub(crate) use crate::elements::slider::SliderInner;
pub(crate) use crate::elements::text::TextInner;
pub(crate) use crate::elements::traits::set_focus_outline_visible;
pub(crate) use crate::elements::window::WindowInternal;

pub(crate) mod internal_helpers;
pub(crate) mod scrollable;

mod audio;
pub mod button;
mod calendar;
mod checkbox;
mod checkboxgroup;
#[cfg(feature = "code_highlighting")]
mod codeeditor;
mod collapsible;
mod container;
mod dropdown;
mod dyn_element;
mod element_data;
mod element_id;
mod element_id_map;
mod image;
#[cfg(feature = "markdown")]
mod markdown;
#[expect(dead_code, reason = "Nav and NavItem are still under development.")]
mod nav;
mod radio;
mod radiogroup;
mod slider;
mod text;
mod text_area;
mod text_editor_state;
mod text_input;
mod tinyvg;
mod traits;
mod video;
mod window;

#[cfg(test)]
mod tests {
    use crate::RendererType;
    use crate::app::WINDOW_MANAGER;

    use super::{Button, Container, Element, Text, WeakDynElement, WeakText, Window};

    #[test]
    fn weak_text_upgrades_to_the_same_element_until_the_last_owner_drops() {
        let text = Text::new("Before");
        let weak: WeakText = text.downgrade();
        let upgraded = weak.clone().upgrade().unwrap();
        upgraded.set_text("After");
        assert_eq!(text.text(), "After");

        drop(text);
        assert!(weak.upgrade().is_some());
        drop(upgraded);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn typed_and_dynamic_handles_survive_detachment_while_owned() {
        let parent = Container::new();
        let button = Button::new();
        let typed = button.downgrade();
        let dynamic: WeakDynElement = button.as_dyn_element().downgrade();
        parent.push_child(button);

        let detached = parent.remove_child(dynamic.upgrade().unwrap()).unwrap();
        assert!(detached == typed.upgrade().unwrap());
        assert!(detached == dynamic.upgrade().unwrap());
        drop(detached);
        assert!(typed.upgrade().is_none());
        assert!(dynamic.upgrade().is_none());
    }

    #[test]
    fn window_manager_keeps_a_window_alive_until_removed() {
        let weak = Window::new_with_renderer("Weak window", RendererType::Blank).downgrade();
        let window = weak.upgrade().unwrap();
        WINDOW_MANAGER.with_borrow_mut(|manager| manager.close_window(&window));
        assert!(weak.upgrade().is_some());
        drop(window);
        assert!(weak.upgrade().is_none());
    }
}
