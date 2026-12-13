use peniko::Color;

use crate::gradient::Gradient;

#[derive(Clone, Debug, PartialEq)]
pub enum Brush {
    Color(Color),
    Gradient(Gradient),
}

impl From<Color> for Brush {
    fn from(color: Color) -> Self {
        Self::Color(color)
    }
}

impl From<Gradient> for Brush {
    fn from(gradient: Gradient) -> Self {
        Self::Gradient(gradient)
    }
}

impl<I> From<Brush> for peniko::Brush<I, Gradient> {
    fn from(brush: Brush) -> Self {
        match brush {
            Brush::Color(color) => Self::Solid(color),
            Brush::Gradient(gradient) => Self::Gradient(gradient),
        }
    }
}

impl<I> From<Gradient> for peniko::Brush<I, Gradient> {
    fn from(gradient: Gradient) -> Self {
        Self::Gradient(gradient)
    }
}

impl Default for Brush {
    fn default() -> Self {
        Brush::Color(Color::BLACK)
    }
}
