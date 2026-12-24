use std::cell::Cell;
use std::rc::Rc;

use retgui::elements::{Button, Checkbox, Container, Dropdown, DropdownItem, Element, Slider, Text, TextInput, Window};
use retgui::style::{AlignItems, Display, FlexDirection, FlexWrap, FontStyle, FontWeight, JustifyContent, Overflow};
use retgui::theme::{
    ColorRole, ColorScheme, MaterialTheme, RoundedCornerShape, ShapeRole, Shapes, Typography, TypographyRole,
};
use retgui::{Color, max_content, pct, px, rgb};
use retgui_builder::{Component, DropdownBuilder, ElementBuilder, SliderBuilder, TextBuilder};

#[derive(Clone)]
pub(crate) struct ThemingDemo {
    settings: Rc<Cell<Settings>>,
    appearance: Text,
}

pub(crate) enum ThemeMessage {
    OpenCompanion,
    Palette(usize),
    TypeScale(usize),
    Corners(usize),
    UseSystemAppearance,
}

impl Component<Container> for ThemingDemo {
    type Message = ThemeMessage;

    fn view(&self) -> Container {
        let hero = column(12)
            .padding_all(px(24))
            .shape_role(ShapeRole::ExtraLarge)
            .background_role(ColorRole::PrimaryContainer)
            .push(Text::h1("Theming").typography_role(TypographyRole::DisplaySmall))
            .push(Text::new(
                "Edit the global theme and compare it across two open windows.",
            ))
            .push(accent_strip())
            .push(action("Open companion window").on_click(|_| ThemeMessage::OpenCompanion));
        column(24)
            .width(pct(100))
            .min_width(px(0))
            .push(hero)
            .push(self.controls())
            .push(field_note())
            .push(colors())
            .push(typography())
            .push(shapes())
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            ThemeMessage::OpenCompanion => {
                let panel = column(16)
                    .width(pct(100))
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .min_height(px(0))
                    .padding_all(px(24))
                    .overflow(Overflow::Clip, Overflow::Scroll)
                    .push(field_note());
                Window::new("Theme - Companion")
                    .display(Display::Flex)
                    .flex_direction(FlexDirection::Column)
                    .push(self.header("Companion preview"))
                    .push(panel);
            }
            ThemeMessage::Palette(index) => self.edit(|s| s.palette = Palette::OPTIONS[index].1),
            ThemeMessage::TypeScale(index) => self.edit(|s| {
                s.type_scale = [TypeScale::Standard, TypeScale::LargePrint, TypeScale::Editorial][index];
            }),
            ThemeMessage::Corners(index) => self.edit(|s| {
                s.corners = [Corners::Material, Corners::Square, Corners::Asymmetric][index];
            }),
            ThemeMessage::UseSystemAppearance => {
                self.edit(|s| s.dark = None);
                self.appearance.set_text("Following system appearance");
            }
        }
    }
}

impl ThemingDemo {
    pub(crate) fn new() -> Self {
        let settings = Settings::default();
        settings.apply();
        Self {
            settings: Rc::new(Cell::new(settings)),
            appearance: Text::new("Following system appearance").typography_role(TypographyRole::BodySmall),
        }
    }

    /// Mount this above the scrolling content so the theme switch is always reachable.
    pub(crate) fn header(&self, title: &str) -> Container {
        let studio = self.clone();
        let switch = Button::new()
            .id("theme-switch")
            .accessibility_label("Switch between light and dark themes")
            .background_role(ColorRole::InverseSurface)
            .flex_shrink(0.0)
            .width(max_content())
            .padding(px(8), px(16), px(8), px(16))
            .push(
                Text::new("Switch theme")
                    .width(max_content())
                    .flex_shrink(0.0)
                    .selectable(false),
            )
            .on_click(move |_| studio.switch_appearance());
        Container::row()
            .width(pct(100))
            .flex_shrink(0.0)
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::SpaceBetween)
            .padding(px(10), px(16), px(10), px(16))
            .background_role(ColorRole::SurfaceContainerLow)
            .border_width(px(0), px(0), px(1), px(0))
            .border_role(ColorRole::OutlineVariant)
            .push(Text::new(title).typography_role(TypographyRole::TitleLarge))
            .push(switch)
    }

    fn switch_appearance(&self) {
        let mut settings = self.settings.get();
        // Studio palettes use the baseline surface, even when the OS switches appearance.
        let dark = MaterialTheme::global().color_scheme.surface != ColorScheme::dark().surface;
        settings.dark = Some(dark);
        self.settings.set(settings);
        MaterialTheme::set_global(settings.theme(dark));
        self.appearance
            .set_text(if dark { "Dark appearance" } else { "Light appearance" });
    }

    fn edit(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings.get();
        change(&mut settings);
        self.settings.set(settings);
        settings.apply();
    }

    fn controls(&self) -> Container {
        column(12)
            .push(Text::h2("Theme settings"))
            .push(
                wrapping_row(14)
                    .push(picker(
                        "Palette",
                        &Palette::OPTIONS.map(|(name, _)| name),
                        ThemeMessage::Palette,
                    ))
                    .push(picker(
                        "Type scale",
                        &["Standard", "Large print", "Editorial"],
                        ThemeMessage::TypeScale,
                    ))
                    .push(picker(
                        "Corners",
                        &["Material", "Square", "Asymmetric"],
                        ThemeMessage::Corners,
                    )),
            )
            .push(
                wrapping_row(12)
                    .align_items(AlignItems::Center)
                    .push(
                        action("Use system appearance")
                            .background_role(ColorRole::SecondaryContainer)
                            .on_click(|_| ThemeMessage::UseSystemAppearance),
                    )
                    .push(&self.appearance),
            )
    }
}

fn column(gap: i32) -> Container {
    Container::column().row_gap(px(gap)).flex_shrink(0.0)
}

fn wrapping_row(gap: i32) -> Container {
    Container::row()
        .wrap(FlexWrap::Wrap)
        .gap(px(gap), px(gap))
        .flex_shrink(0.0)
}

fn action(label: &str) -> Button {
    Button::new()
        .accessibility_label(label)
        .push(Text::new(label).selectable(false))
}

fn accent_strip() -> Container {
    let strip = wrapping_row(4);
    for (label, role) in [
        ("Primary", ColorRole::Primary),
        ("Secondary", ColorRole::Secondary),
        ("Tertiary", ColorRole::Tertiary),
    ] {
        strip.push_child(
            Container::new()
                .flex_grow(1.0)
                .flex_basis(px(92))
                .padding_all(px(10))
                .background_role(role)
                .shape_role(ShapeRole::ExtraSmall)
                .push(Text::new(label).typography_role(TypographyRole::LabelMedium)),
        );
    }
    strip
}

fn picker(label: &str, choices: &[&str], choose: fn(usize) -> ThemeMessage) -> Container {
    let title = Text::new(label).typography_role(TypographyRole::LabelLarge);
    let menu = Dropdown::new()
        .width(px(160))
        .min_height(px(36))
        .accessibility_labelled_by(&title);
    for choice in choices {
        menu.push_child(DropdownItem::new(
            Text::new(choice).selectable(false).padding_vertical(px(4)),
        ));
    }
    column(4).push(title).push(
        menu.selected_item(0)
            .on_dropdown_item_selected(move |event| choose(event.index)),
    )
}

fn field_note() -> Container {
    let title = Text::new("Observation").typography_role(TypographyRole::LabelLarge);
    let entry = TextInput::new("Tide pools at first light")
        .width(pct(100))
        .accessibility_labelled_by(&title);
    let confidence = Text::new("Confidence · 70%").typography_role(TypographyRole::LabelLarge);
    let readout = confidence.clone();
    let slider = Slider::new(18.0)
        .value(70.0)
        .step(5.0)
        .width(px(160))
        .accessibility_label("Observation confidence")
        .on_slider_value_changed(move |event| {
            readout.set_text(&["Confidence · ", &event.value.round().to_string(), "%"].concat());
        });
    column(12)
        .padding_all(px(20))
        .background_role(ColorRole::SurfaceContainer)
        .shape_role(ShapeRole::Large)
        .push(Text::h2("Field note"))
        .push(title)
        .push(entry)
        .push(confidence)
        .push(slider)
        .push(
            Checkbox::new("Mark for review", false)
                .align_items(AlignItems::Center)
                .push(Text::new("Mark for review").selectable(false)),
        )
        .push(
            Text::new("Field ID · NK–042 · fixed 14 px")
                .font_size(14.0)
                .color_role(ColorRole::OnSurfaceVariant),
        )
}

#[derive(Clone, Copy, Default)]
enum Palette {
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
enum TypeScale {
    #[default]
    Standard,
    LargePrint,
    Editorial,
}

#[derive(Clone, Copy, Default)]
enum Corners {
    #[default]
    Material,
    Square,
    Asymmetric,
}

#[derive(Clone, Copy, Default)]
struct Settings {
    palette: Palette,
    type_scale: TypeScale,
    corners: Corners,
    /// None follows the system. The switch in the header selects a fixed appearance.
    dark: Option<bool>,
}

impl Settings {
    fn theme(self, dark: bool) -> MaterialTheme {
        MaterialTheme {
            color_scheme: self.palette.scheme(dark),
            typography: self.type_scale.typography(),
            shapes: self.corners.shapes(),
        }
    }

    fn apply(self) {
        match self.dark {
            Some(dark) => MaterialTheme::update_global(|theme| *theme = self.theme(dark)),
            None => MaterialTheme::follow_system(self.theme(false), self.theme(true)),
        }
    }
}

impl Palette {
    const OPTIONS: [(&'static str, Self); 8] = [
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
                rgb(0, 32, 29),
                rgb(0, 56, 51),
                rgb(0, 81, 73),
                rgb(0, 107, 96),
                rgb(114, 218, 200),
                rgb(145, 247, 228),
            ],
            Self::Glacier => [
                rgb(0, 29, 52),
                rgb(0, 51, 86),
                rgb(0, 74, 121),
                rgb(0, 99, 157),
                rgb(148, 204, 255),
                rgb(206, 229, 255),
            ],
            Self::Terracotta => [
                rgb(55, 14, 0),
                rgb(90, 28, 6),
                rgb(124, 49, 24),
                rgb(154, 71, 43),
                rgb(255, 181, 155),
                rgb(255, 219, 206),
            ],
            Self::Saffron => [
                rgb(38, 26, 0),
                rgb(65, 46, 0),
                rgb(94, 67, 0),
                rgb(123, 89, 0),
                rgb(244, 191, 65),
                rgb(255, 223, 149),
            ],
            Self::Orchard => [
                rgb(10, 32, 5),
                rgb(26, 56, 18),
                rgb(48, 80, 38),
                rgb(70, 105, 59),
                rgb(170, 211, 152),
                rgb(198, 239, 179),
            ],
            Self::Rosewood => [
                rgb(58, 6, 31),
                rgb(90, 22, 53),
                rgb(119, 44, 75),
                rgb(148, 66, 99),
                rgb(255, 176, 206),
                rgb(255, 217, 230),
            ],
            Self::Sakura => [
                rgb(53, 17, 24),
                rgb(80, 36, 45),
                rgb(108, 55, 65),
                rgb(141, 77, 89),
                rgb(250, 181, 194),
                rgb(255, 218, 225),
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

fn colors() -> Container {
    use ColorRole::*;
    let accents = [
        (Primary, "Primary"),
        (PrimaryContainer, "Primary container"),
        (Secondary, "Secondary"),
        (SecondaryContainer, "Secondary container"),
        (Tertiary, "Tertiary"),
        (TertiaryContainer, "Tertiary container"),
        (Error, "Error"),
        (ErrorContainer, "Error container"),
    ];
    let surfaces = [
        (Background, "Background"),
        (Surface, "Surface"),
        (SurfaceVariant, "Surface variant"),
        (SurfaceDim, "Dim"),
        (SurfaceBright, "Bright"),
        (SurfaceContainerLowest, "Lowest"),
        (SurfaceContainerLow, "Low"),
        (SurfaceContainer, "Container"),
        (SurfaceContainerHigh, "High"),
        (SurfaceContainerHighest, "Highest"),
        (InverseSurface, "Inverse surface"),
    ];
    let fixed = [
        (PrimaryFixed, "Primary fixed"),
        (PrimaryFixedDim, "Primary fixed dim"),
        (SecondaryFixed, "Secondary fixed"),
        (SecondaryFixedDim, "Secondary fixed dim"),
        (TertiaryFixed, "Tertiary fixed"),
        (TertiaryFixedDim, "Tertiary fixed dim"),
    ];
    column(14)
        .push(Text::h2("Color roles"))
        .push(Text::new("Each letter pair uses the content color for its surface. Fixed accents keep their tones in both appearances."))
        .push(swatches("Accents", &accents))
        .push(swatches("Surfaces", &surfaces))
        .push(swatches("Fixed accents", &fixed))
        .push(swatches("Borders and effects", &[
            (Outline, "Outline"), (OutlineVariant, "Outline variant"), (InversePrimary, "Inverse primary"),
            (SurfaceTint, "Surface tint"), (Scrim, "Scrim"), (Shadow, "Shadow"),
        ]))
}

fn swatches(title: &str, roles: &[(ColorRole, &str)]) -> Container {
    let row = wrapping_row(8);
    for &(role, name) in roles {
        let sample = Container::row()
            .height(px(54))
            .align_items(AlignItems::Center)
            .padding_horizontal(px(12))
            .background_role(role)
            .shape_role(ShapeRole::Small);
        if role.content_role().is_some() {
            let letters = Text::new("Aa").typography_role(TypographyRole::TitleLarge);
            match role {
                ColorRole::PrimaryFixedDim => letters.set_color_role(ColorRole::OnPrimaryFixedVariant),
                ColorRole::SecondaryFixedDim => letters.set_color_role(ColorRole::OnSecondaryFixedVariant),
                ColorRole::TertiaryFixedDim => letters.set_color_role(ColorRole::OnTertiaryFixedVariant),
                _ => {}
            }
            sample.push_child(letters);
        }
        row.push_child(
            column(4)
                .width(px(132))
                .push(sample)
                .push(Text::new(name).typography_role(TypographyRole::LabelMedium)),
        );
    }
    column(8)
        .push(Text::h3(title).typography_role(TypographyRole::TitleMedium))
        .push(row)
}

fn typography() -> Container {
    use TypographyRole::*;
    let groups = [
        ("Display", [DisplayLarge, DisplayMedium, DisplaySmall], "Open water"),
        (
            "Headline",
            [HeadlineLarge, HeadlineMedium, HeadlineSmall],
            "Along the coast",
        ),
        ("Title", [TitleLarge, TitleMedium, TitleSmall], "North inlet"),
        (
            "Body",
            [BodyLarge, BodyMedium, BodySmall],
            "Water settles into pools between the rocks.",
        ),
        ("Label", [LabelLarge, LabelMedium, LabelSmall], "Survey complete"),
    ];
    let section = column(12).push(Text::h2("Type scale"));
    for (group, roles, sample) in groups {
        let card = column(8)
            .padding_all(px(16))
            .background_role(ColorRole::SurfaceContainerLow)
            .shape_role(ShapeRole::Medium)
            .push(
                Text::h3(group)
                    .typography_role(TitleMedium)
                    .color_role(ColorRole::Primary),
            );
        for (size, role) in ["Large", "Medium", "Small"].into_iter().zip(roles) {
            card.push_child(
                wrapping_row(10)
                    .align_items(AlignItems::Center)
                    .push(
                        Text::new(size)
                            .width(px(64))
                            .typography_role(LabelMedium)
                            .color_role(ColorRole::OnSurfaceVariant),
                    )
                    .push(Text::new(sample).typography_role(role)),
            );
        }
        section.push_child(card);
    }
    section
}

fn shapes() -> Container {
    let row = wrapping_row(10);
    for (name, role) in [
        ("Extra small", ShapeRole::ExtraSmall),
        ("Small", ShapeRole::Small),
        ("Medium", ShapeRole::Medium),
        ("Large", ShapeRole::Large),
        ("Extra large", ShapeRole::ExtraLarge),
    ] {
        row.push_child(
            column(6)
                .width(px(116))
                .push(
                    Container::new()
                        .height(px(72))
                        .shape_role(role)
                        .background_role(ColorRole::TertiaryContainer)
                        .border_width_all(px(2))
                        .border_role(ColorRole::Tertiary),
                )
                .push(Text::new(name).typography_role(TypographyRole::LabelLarge)),
        );
    }
    column(10).push(Text::h2("Shape scale")).push(row)
}
