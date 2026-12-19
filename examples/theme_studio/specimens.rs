use retgui::elements::{Container, Element, Text};
use retgui::px;
use retgui::style::AlignItems;
use retgui::theme::{ColorRole, ShapeRole, TypographyRole};
use retgui_builder::ElementBuilder;

use super::{column, wrapping_row};

pub(super) fn colors() -> Container {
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
        let sample = Container::new()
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

pub(super) fn typography() -> Container {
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

pub(super) fn shapes() -> Container {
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
