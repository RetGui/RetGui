use retgui::style::{FontStyle, FontWeight};
use retgui::theme::{ColorScheme, MaterialTheme, RoundedCornerShape, Shapes, Typography};
use retgui::{Color, rgb};

#[derive(Clone, Copy, Default)]
pub(super) enum Palette {
    #[default]
    Violet,
    Tidepool,
    Glacier,
    Terracotta,
    Saffron,
    Orchard,
    Rosewood,
    Sakura,
}

#[derive(Clone, Copy, Default)]
pub(super) enum TypeScale {
    #[default]
    Standard,
    LargePrint,
    Editorial,
}

#[derive(Clone, Copy, Default)]
pub(super) enum Corners {
    #[default]
    Material,
    Square,
    Asymmetric,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Settings {
    pub palette: Palette,
    pub type_scale: TypeScale,
    pub corners: Corners,
    /// None follows the system. The switch in the header selects a fixed appearance.
    pub dark: Option<bool>,
}

impl Settings {
    pub fn theme(self, dark: bool) -> MaterialTheme {
        MaterialTheme {
            color_scheme: self.palette.scheme(dark),
            typography: self.type_scale.typography(),
            shapes: self.corners.shapes(),
        }
    }

    pub fn apply(self) {
        match self.dark {
            Some(dark) => MaterialTheme::update_global(|theme| *theme = self.theme(dark)),
            None => MaterialTheme::follow_system(self.theme(false), self.theme(true)),
        }
    }
}

impl Palette {
    pub(super) const OPTIONS: [(&'static str, Self); 8] = [
        ("Material violet", Self::Violet),
        ("Tidepool", Self::Tidepool),
        ("Glacier", Self::Glacier),
        ("Terracotta", Self::Terracotta),
        ("Saffron", Self::Saffron),
        ("Orchard", Self::Orchard),
        ("Rosewood", Self::Rosewood),
        ("Sakura", Self::Sakura),
    ];

    fn scheme(self, dark: bool) -> ColorScheme {
        let base = if dark {
            ColorScheme::dark()
        } else {
            ColorScheme::light()
        };
        let [tone10, tone20, tone30, tone40, tone80, tone90] = match self {
            Self::Violet => return base,
            Self::Tidepool => [
                rgb(0, 32, 29), rgb(0, 56, 51), rgb(0, 81, 73),
                rgb(0, 107, 96), rgb(114, 218, 200), rgb(145, 247, 228),
            ],
            Self::Glacier => [
                rgb(0, 29, 52), rgb(0, 51, 86), rgb(0, 74, 121),
                rgb(0, 99, 157), rgb(148, 204, 255), rgb(206, 229, 255),
            ],
            Self::Terracotta => [
                rgb(55, 14, 0), rgb(90, 28, 6), rgb(124, 49, 24),
                rgb(154, 71, 43), rgb(255, 181, 155), rgb(255, 219, 206),
            ],
            Self::Saffron => [
                rgb(38, 26, 0), rgb(65, 46, 0), rgb(94, 67, 0),
                rgb(123, 89, 0), rgb(244, 191, 65), rgb(255, 223, 149),
            ],
            Self::Orchard => [
                rgb(10, 32, 5), rgb(26, 56, 18), rgb(48, 80, 38),
                rgb(70, 105, 59), rgb(170, 211, 152), rgb(198, 239, 179),
            ],
            Self::Rosewood => [
                rgb(58, 6, 31), rgb(90, 22, 53), rgb(119, 44, 75),
                rgb(148, 66, 99), rgb(255, 176, 206), rgb(255, 217, 230),
            ],
            Self::Sakura => [
                rgb(53, 17, 24), rgb(80, 36, 45), rgb(108, 55, 65),
                rgb(141, 77, 89), rgb(250, 181, 194), rgb(255, 218, 225),
            ],
        };
        let primary = if dark { tone80 } else { tone40 };
        ColorScheme {
            primary,
            on_primary: if dark { tone20 } else { Color::WHITE },
            primary_container: if dark { tone30 } else { tone90 },
            on_primary_container: if dark { tone90 } else { tone10 },
            inverse_primary: if dark { tone40 } else { tone80 },
            surface_tint: primary,
            primary_fixed: tone90,
            primary_fixed_dim: tone80,
            on_primary_fixed: tone10,
            on_primary_fixed_variant: tone30,
            ..base
        }
    }
}

impl TypeScale {
    fn typography(self) -> Typography {
        let mut t = Typography::default();
        match self {
            Self::Standard => {}
            Self::LargePrint => {
                for style in [
                    &mut t.display_large,
                    &mut t.display_medium,
                    &mut t.display_small,
                    &mut t.headline_large,
                    &mut t.headline_medium,
                    &mut t.headline_small,
                    &mut t.title_large,
                    &mut t.title_medium,
                    &mut t.title_small,
                    &mut t.body_large,
                    &mut t.body_medium,
                    &mut t.body_small,
                    &mut t.label_large,
                    &mut t.label_medium,
                    &mut t.label_small,
                ] {
                    style.font_size *= 1.25;
                    style.line_height *= 1.25;
                    style.letter_spacing *= 1.25;
                }
            }
            Self::Editorial => {
                for style in [&mut t.display_large, &mut t.display_medium, &mut t.display_small] {
                    style.font_style = FontStyle::Italic;
                    style.letter_spacing = -0.5;
                }
                for style in [&mut t.title_large, &mut t.title_medium, &mut t.title_small] {
                    style.font_weight = FontWeight::BOLD;
                }
            }
        }
        t
    }
}

impl Corners {
    fn shapes(self) -> Shapes {
        let corner = |radius| match self {
            Self::Material => RoundedCornerShape::all(radius),
            Self::Square => RoundedCornerShape::all(0.0),
            Self::Asymmetric => RoundedCornerShape {
                top_left: radius * 2.0,
                bottom_right: radius * 2.0,
                ..RoundedCornerShape::default()
            },
        };
        Shapes {
            extra_small: corner(4.0),
            small: corner(8.0),
            medium: corner(12.0),
            large: corner(16.0),
            extra_large: corner(28.0),
        }
    }
}
