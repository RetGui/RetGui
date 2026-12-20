pub use color_scheme::{ColorRole, ColorScheme};
pub use shapes::{RoundedCornerShape, ShapeRole, Shapes};
pub use typography::{TypeStyle, Typography, TypographyRole};

mod color_scheme;
pub(crate) mod global;
pub(crate) mod scope;
mod shapes;
mod typography;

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
