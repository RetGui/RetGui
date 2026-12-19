//! The same theme editor runs on its own and as a page in the widget gallery.

use std::cell::Cell;
use std::rc::Rc;

use retgui::elements::{Button, Checkbox, Container, Dropdown, Element, Slider, Text, TextInput, Window};
use retgui::style::{AlignItems, FlexDirection, FlexWrap, JustifyContent, Overflow};
use retgui::theme::{ColorRole, ColorScheme, MaterialTheme, ShapeRole, TypographyRole};
use retgui::{max_content, pct, px};
use retgui_builder::{DropdownBuilder, ElementBuilder, SliderBuilder, TextBuilder};

use settings::{Corners, Palette, Settings, TypeScale};

mod settings;
mod specimens;

#[derive(Clone)]
pub struct ThemeStudio {
    settings: Rc<Cell<Settings>>,
    appearance: Text,
}

impl Default for ThemeStudio {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeStudio {
    pub fn new() -> Self {
        let settings = Settings::default();
        settings.apply();
        Self {
            settings: Rc::new(Cell::new(settings)),
            appearance: Text::new("Following system appearance").typography_role(TypographyRole::BodySmall),
        }
    }

    /// Mount this above the scrolling content so the theme switch is always reachable.
    pub fn header(&self, title: &str) -> Container {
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
        Container::new()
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

    pub fn showcase(&self) -> Container {
        let studio = self.clone();
        let hero = column(12)
            .padding_all(px(24))
            .shape_role(ShapeRole::ExtraLarge)
            .background_role(ColorRole::PrimaryContainer)
            .push(Text::h1("Theme studio").typography_role(TypographyRole::DisplaySmall))
            .push(Text::new(
                "Edit the global theme and compare it across two open windows.",
            ))
            .push(accent_strip())
            .push(action("Open companion window").on_click(move |_| {
                let panel = column(16)
                    .width(pct(100))
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .min_height(px(0))
                    .padding_all(px(24))
                    .overflow(Overflow::Clip, Overflow::Scroll)
                    .push(field_note());
                Window::new("Theme Studio · Companion")
                    .flex_direction(FlexDirection::Column)
                    .push(studio.header("Companion preview"))
                    .push(panel);
            }));
        column(24)
            .width(pct(100))
            .min_width(px(0))
            .push(hero)
            .push(self.controls())
            .push(field_note())
            .push(specimens::colors())
            .push(specimens::typography())
            .push(specimens::shapes())
    }

    fn controls(&self) -> Container {
        let palette = self.clone();
        let typography = self.clone();
        let shapes = self.clone();
        let system = self.clone();
        column(12)
            .push(Text::h2("Theme settings"))
            .push(
                wrapping_row(14)
                    .push(picker(
                        "Palette",
                        &Palette::OPTIONS.map(|(name, _)| name),
                        move |index| palette.edit(|s| s.palette = Palette::OPTIONS[index].1),
                    ))
                    .push(picker(
                        "Type scale",
                        &["Standard", "Large print", "Editorial"],
                        move |index| {
                            typography.edit(|s| {
                                s.type_scale = [TypeScale::Standard, TypeScale::LargePrint, TypeScale::Editorial][index]
                            });
                        },
                    ))
                    .push(picker("Corners", &["Material", "Square", "Asymmetric"], move |index| {
                        shapes.edit(|s| s.corners = [Corners::Material, Corners::Square, Corners::Asymmetric][index]);
                    })),
            )
            .push(
                wrapping_row(12)
                    .align_items(AlignItems::Center)
                    .push(
                        action("Use system appearance")
                            .background_role(ColorRole::SecondaryContainer)
                            .on_click(move |_| {
                                system.edit(|s| s.dark = None);
                                system.appearance.set_text("Following system appearance");
                            }),
                    )
                    .push(&self.appearance),
            )
    }
}

fn column(gap: i32) -> Container {
    Container::new()
        .flex_direction(FlexDirection::Column)
        .row_gap(px(gap))
        .flex_shrink(0.0)
}

fn wrapping_row(gap: i32) -> Container {
    Container::new()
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

fn picker(label: &str, choices: &[&str], choose: impl Fn(usize) + 'static) -> Container {
    let title = Text::new(label).typography_role(TypographyRole::LabelLarge);
    let menu = Dropdown::new()
        .width(px(160))
        .min_height(px(36))
        .accessibility_labelled_by(&title);
    for choice in choices {
        menu.push_child(Text::new(choice).selectable(false).padding_vertical(px(4)));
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
