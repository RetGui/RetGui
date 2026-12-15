#[cfg(all(
    feature = "video",
    any(
        target_arch = "wasm32",
        all(
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64"),
            any(
                all(target_os = "windows", target_env = "msvc"),
                all(target_os = "linux", target_env = "gnu"),
                target_os = "macos"
            )
        )
    )
))]
pub use video::Video;
#[cfg(feature = "audio")]
pub use crate::elements::audio::Audio;
pub use crate::elements::button::Button;
pub use crate::elements::calendar::Calendar;
pub use crate::elements::checkbox::Checkbox;
pub use crate::elements::checkboxgroup::CheckboxGroup;
#[cfg(feature = "code_highlighting")]
pub use crate::elements::codeeditor::CodeEditor;
pub use crate::elements::collapsible::Collapsible;
pub use crate::elements::collapsible::collapsible_title::CollapsibleTitle;
pub use crate::elements::container::Container;
pub use crate::elements::dropdown::Dropdown;
pub use crate::elements::dyn_element::DynElement;
pub use crate::elements::image::Image;
#[cfg(feature = "markdown")]
pub use crate::elements::markdown::render_markdown;
pub use crate::elements::radio::Radio;
pub use crate::elements::radiogroup::RadioGroup;
pub use crate::elements::scrollable::{ScrollOptions, ScrollState, ScrollToBox};
pub use crate::elements::slider::{Slider, SliderDirection};
pub use crate::elements::text::Text;
pub use crate::elements::text_area::{TextArea, TextAreaInner};
pub use crate::elements::text_input::{TextInput, TextInputInner};
pub use crate::elements::tinyvg::TinyVg;
pub use crate::elements::traits::{AsElement, Element, ElementData, ElementInternals};
pub use crate::elements::window::Window;

pub(crate) use crate::elements::element_id_map::ElementIdMap;
pub(crate) use crate::elements::radio::RadioInner;
pub(crate) use crate::elements::slider::SliderInner;
pub(crate) use crate::elements::text::TextInner;
pub(crate) use crate::elements::traits::set_focus_outline_visible;
pub(crate) use crate::elements::window::WindowInternal;

pub(crate) mod internal_helpers;
pub(crate) mod scrollable;

#[cfg(feature = "audio")]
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
mod radio;
mod radiogroup;
mod slider;
mod text;
mod text_area;
mod text_editor_state;
mod text_input;
mod tinyvg;
mod traits;
mod window;

#[cfg(test)]
pub(crate) use traits::builder::ElementBuilder;

#[cfg(all(
    feature = "video",
    any(
        target_arch = "wasm32",
        all(
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64"),
            any(
                all(target_os = "windows", target_env = "msvc"),
                all(target_os = "linux", target_env = "gnu"),
                target_os = "macos"
            )
        )
    )
))]
mod video;
