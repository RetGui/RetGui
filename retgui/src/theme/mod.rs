//! Global Material 3 theming on RetGui's UI thread.
//!
//! Read the current theme with [`MaterialTheme::global`]. Install or edit it to
//! apply Material defaults to every window. Widgets keep their semantic roles,
//! and surfaces supply a matching content color to nested text.
//!
//! ```
//! use retgui::elements::{Container, Element, Text};
//! use retgui::theme::{ColorRole, MaterialTheme, ShapeRole, TypographyRole};
//!
//! MaterialTheme::set_global(MaterialTheme::dark());
//! MaterialTheme::update_global(|theme| theme.typography.title_large.font_size = 24.0);
//! let card = Container::new();
//! card.set_background_role(ColorRole::SecondaryContainer);
//! card.set_shape_role(ShapeRole::Medium);
//! let title = Text::new("Inbox");
//! title.set_typography_role(TypographyRole::TitleLarge);
//! card.push_child(title);
//! ```

pub use color_scheme::{ColorRole, ColorScheme};
pub use shapes::{RoundedCornerShape, ShapeRole, Shapes};
pub use typography::{TypeStyle, Typography, TypographyRole};

mod color_scheme;
pub(crate) mod global;
pub(crate) mod scope;
mod shapes;
mod typography;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialTheme {
    pub color_scheme: ColorScheme,
    pub typography: Typography,
    pub shapes: Shapes,
}

impl MaterialTheme {
    pub fn light() -> Self {
        Self::default()
    }

    pub fn dark() -> Self {
        Self {
            color_scheme: ColorScheme::dark(),
            ..Self::default()
        }
    }
}
