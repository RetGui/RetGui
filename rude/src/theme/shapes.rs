/// Corner radii in logical pixels, clockwise from the top left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoundedCornerShape {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl RoundedCornerShape {
    pub const fn all(radius: f32) -> Self {
        Self {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
    }

    pub(crate) fn radii(self) -> [(f32, f32); 4] {
        [self.top_left, self.top_right, self.bottom_right, self.bottom_left].map(|radius| (radius, radius))
    }
}

/// [Material 3 corner radius scale](https://m3.material.io/styles/shape/corner-radius-scale).
#[derive(Clone, Debug, PartialEq)]
pub struct Shapes {
    pub extra_small: RoundedCornerShape,
    pub small: RoundedCornerShape,
    pub medium: RoundedCornerShape,
    pub large: RoundedCornerShape,
    pub extra_large: RoundedCornerShape,
}

/// [Material 3 corner radius scale](https://m3.material.io/styles/shape/corner-radius-scale).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeRole {
    ExtraSmall,
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl Default for Shapes {
    fn default() -> Self {
        Self {
            extra_small: RoundedCornerShape::all(4.0),
            small: RoundedCornerShape::all(8.0),
            medium: RoundedCornerShape::all(12.0),
            large: RoundedCornerShape::all(16.0),
            extra_large: RoundedCornerShape::all(28.0),
        }
    }
}

impl ShapeRole {
    pub fn resolve(self, shapes: &Shapes) -> RoundedCornerShape {
        match self {
            Self::ExtraSmall => shapes.extra_small,
            Self::Small => shapes.small,
            Self::Medium => shapes.medium,
            Self::Large => shapes.large,
            Self::ExtraLarge => shapes.extra_large,
        }
    }
}
