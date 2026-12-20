use crate::style::{FontStyle, FontWeight};

/// Metrics for one Material type role, in logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeStyle {
    pub font_family: String,
    pub font_weight: FontWeight,
    pub font_style: FontStyle,
    pub font_size: f32,
    pub line_height: f32,
    pub letter_spacing: f32,
}

impl TypeStyle {
    pub fn new(font_size: f32, line_height: f32, letter_spacing: f32, font_weight: FontWeight) -> Self {
        Self {
            font_family: String::from("Roboto"),
            font_weight,
            font_style: FontStyle::Normal,
            font_size,
            line_height,
            letter_spacing,
        }
    }
}

/// The [Material 3 type scale](https://m3.material.io/styles/typography/type-scale-tokens).
#[derive(Clone, Debug, PartialEq)]
pub struct Typography {
    pub display_large: TypeStyle,
    pub display_medium: TypeStyle,
    pub display_small: TypeStyle,
    pub headline_large: TypeStyle,
    pub headline_medium: TypeStyle,
    pub headline_small: TypeStyle,
    pub title_large: TypeStyle,
    pub title_medium: TypeStyle,
    pub title_small: TypeStyle,
    pub body_large: TypeStyle,
    pub body_medium: TypeStyle,
    pub body_small: TypeStyle,
    pub label_large: TypeStyle,
    pub label_medium: TypeStyle,
    pub label_small: TypeStyle,
}

/// [Material 3 type scale](https://m3.material.io/styles/typography/type-scale-tokens).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypographyRole {
    DisplayLarge,
    DisplayMedium,
    DisplaySmall,
    HeadlineLarge,
    HeadlineMedium,
    HeadlineSmall,
    TitleLarge,
    TitleMedium,
    TitleSmall,
    #[default]
    BodyLarge,
    BodyMedium,
    BodySmall,
    LabelLarge,
    LabelMedium,
    LabelSmall,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            display_large: TypeStyle::new(57.0, 64.0, -0.25, FontWeight::NORMAL),
            display_medium: TypeStyle::new(45.0, 52.0, 0.0, FontWeight::NORMAL),
            display_small: TypeStyle::new(36.0, 44.0, 0.0, FontWeight::NORMAL),
            headline_large: TypeStyle::new(32.0, 40.0, 0.0, FontWeight::NORMAL),
            headline_medium: TypeStyle::new(28.0, 36.0, 0.0, FontWeight::NORMAL),
            headline_small: TypeStyle::new(24.0, 32.0, 0.0, FontWeight::NORMAL),
            title_large: TypeStyle::new(22.0, 28.0, 0.0, FontWeight::NORMAL),
            title_medium: TypeStyle::new(16.0, 24.0, 0.15, FontWeight::MEDIUM),
            title_small: TypeStyle::new(14.0, 20.0, 0.1, FontWeight::MEDIUM),
            body_large: TypeStyle::new(16.0, 24.0, 0.5, FontWeight::NORMAL),
            body_medium: TypeStyle::new(14.0, 20.0, 0.25, FontWeight::NORMAL),
            body_small: TypeStyle::new(12.0, 16.0, 0.4, FontWeight::NORMAL),
            label_large: TypeStyle::new(14.0, 20.0, 0.1, FontWeight::MEDIUM),
            label_medium: TypeStyle::new(12.0, 16.0, 0.5, FontWeight::MEDIUM),
            label_small: TypeStyle::new(11.0, 16.0, 0.5, FontWeight::MEDIUM),
        }
    }
}

impl TypographyRole {
    pub fn resolve(self, typography: &Typography) -> &TypeStyle {
        match self {
            Self::DisplayLarge => &typography.display_large,
            Self::DisplayMedium => &typography.display_medium,
            Self::DisplaySmall => &typography.display_small,
            Self::HeadlineLarge => &typography.headline_large,
            Self::HeadlineMedium => &typography.headline_medium,
            Self::HeadlineSmall => &typography.headline_small,
            Self::TitleLarge => &typography.title_large,
            Self::TitleMedium => &typography.title_medium,
            Self::TitleSmall => &typography.title_small,
            Self::BodyLarge => &typography.body_large,
            Self::BodyMedium => &typography.body_medium,
            Self::BodySmall => &typography.body_small,
            Self::LabelLarge => &typography.label_large,
            Self::LabelMedium => &typography.label_medium,
            Self::LabelSmall => &typography.label_small,
        }
    }
}
