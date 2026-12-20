pub use component::{Component, IntoElement};
#[cfg(feature = "audio")]
pub use constructors::audio;
#[cfg(feature = "code_highlighting")]
pub use constructors::code_editor;
pub use constructors::{
    button, calendar, checkbox, checkbox_group, collapsible, collapsible_title, column, container, dropdown,
    dropdown_item, h1, h2, h3, h4, h5, h6, image, radio, radio_group, row, slider, text, text_area, text_input,
    tiny_vg, window,
};
pub use element::ElementBuilder;
#[cfg(feature = "audio")]
pub use elements::AudioBuilder;
pub use elements::{
    CalendarBuilder, CollapsibleBuilder, DropdownBuilder, ImageBuilder, RadioBuilder, SliderBuilder, TextAreaBuilder,
    TextBuilder, TextInputBuilder, TinyVgBuilder,
};

use retgui::elements::Element;

mod component;
mod constructors;
mod element;
mod elements;

pub struct Builder<E: Element> {
    element: E,
}

impl<E: Element> Builder<E> {
    pub fn new(element: E) -> Self {
        Self { element }
    }

    pub fn build(self) -> E {
        self.element
    }
}

impl<E: Element> From<E> for Builder<E> {
    fn from(element: E) -> Self {
        Self::new(element)
    }
}

pub trait IntoBuilder: Element {
    fn builder(self) -> Builder<Self> {
        Builder::new(self)
    }
}

impl<E: Element> IntoBuilder for E {}

impl<E: Element> ElementBuilder for Builder<E> {
    type Element = E;

    fn element(&self) -> &E {
        &self.element
    }
}

impl<E: Element> ElementBuilder for E {
    type Element = E;

    fn element(&self) -> &E {
        self
    }
}

impl<E: Element> retgui::elements::AsElement for Builder<E> {
    fn with<R>(&self, callback: impl FnOnce(&dyn retgui::elements::ElementInternals) -> R) -> R {
        self.element.with(callback)
    }

    fn with_mut<R>(&self, callback: impl FnOnce(&mut dyn retgui::elements::ElementInternals) -> R) -> R {
        self.element.with_mut(callback)
    }
}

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
mod video_support {
    use std::path::Path;

    use retgui::elements::Video;

    use crate::{Builder, ElementBuilder};

    pub fn video(path: &Path) -> Builder<Video> {
        Builder::new(Video::new(path))
    }

    pub trait VideoBuilder: ElementBuilder<Element = Video> {
        fn controls(self, controls: bool) -> Self {
            self.element().set_controls(controls);
            self
        }
    }

    impl<B: ElementBuilder<Element = Video>> VideoBuilder for B {}
}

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
pub use video_support::{VideoBuilder, video};
