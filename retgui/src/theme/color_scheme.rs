use crate::Color;

const fn rgb24(value: u32) -> Color {
    Color::from_rgb8((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// [Material 3 color roles](https://m3.material.io/styles/color/roles). Override individual fields on a light or dark scheme.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorScheme {
    pub primary: Color,
    pub on_primary: Color,
    pub primary_container: Color,
    pub on_primary_container: Color,

    pub inverse_primary: Color,

    pub secondary: Color,
    pub on_secondary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,

    pub tertiary: Color,
    pub on_tertiary: Color,
    pub tertiary_container: Color,
    pub on_tertiary_container: Color,

    pub error: Color,
    pub on_error: Color,
    pub error_container: Color,
    pub on_error_container: Color,

    pub background: Color,
    pub on_background: Color,

    pub surface: Color,
    pub on_surface: Color,
    pub surface_variant: Color,
    pub on_surface_variant: Color,
    pub inverse_surface: Color,
    pub inverse_on_surface: Color,
    pub surface_tint: Color,
    pub surface_dim: Color,
    pub surface_bright: Color,
    pub surface_container_lowest: Color,
    pub surface_container_low: Color,
    pub surface_container: Color,
    pub surface_container_high: Color,
    pub surface_container_highest: Color,

    pub outline: Color,
    pub outline_variant: Color,

    pub scrim: Color,
    pub shadow: Color,

    pub primary_fixed: Color,
    pub primary_fixed_dim: Color,
    pub on_primary_fixed: Color,
    pub on_primary_fixed_variant: Color,

    pub secondary_fixed: Color,
    pub secondary_fixed_dim: Color,
    pub on_secondary_fixed: Color,
    pub on_secondary_fixed_variant: Color,

    pub tertiary_fixed: Color,
    pub tertiary_fixed_dim: Color,
    pub on_tertiary_fixed: Color,
    pub on_tertiary_fixed_variant: Color,
}

/// A [Material 3 color role](https://m3.material.io/styles/color/roles) resolved against the global theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorRole {
    Primary,
    OnPrimary,
    PrimaryContainer,
    OnPrimaryContainer,

    InversePrimary,

    Secondary,
    OnSecondary,
    SecondaryContainer,
    OnSecondaryContainer,

    Tertiary,
    OnTertiary,
    TertiaryContainer,
    OnTertiaryContainer,

    Error,
    OnError,
    ErrorContainer,
    OnErrorContainer,

    Background,
    OnBackground,

    Surface,
    OnSurface,
    SurfaceVariant,
    OnSurfaceVariant,
    InverseSurface,
    InverseOnSurface,
    SurfaceTint,
    SurfaceDim,
    SurfaceBright,
    SurfaceContainerLowest,
    SurfaceContainerLow,
    SurfaceContainer,
    SurfaceContainerHigh,
    SurfaceContainerHighest,

    Outline,
    OutlineVariant,

    Scrim,
    Shadow,

    PrimaryFixed,
    PrimaryFixedDim,
    OnPrimaryFixed,
    OnPrimaryFixedVariant,

    SecondaryFixed,
    SecondaryFixedDim,
    OnSecondaryFixed,
    OnSecondaryFixedVariant,

    TertiaryFixed,
    TertiaryFixedDim,
    OnTertiaryFixed,
    OnTertiaryFixedVariant,
}

impl ColorScheme {
    pub const fn light() -> Self {
        Self {
            primary: rgb24(0x6750A4),
            on_primary: rgb24(0xFFFFFF),
            primary_container: rgb24(0xEADDFF),
            on_primary_container: rgb24(0x21005D),

            inverse_primary: rgb24(0xD0BCFF),

            secondary: rgb24(0x625B71),
            on_secondary: rgb24(0xFFFFFF),
            secondary_container: rgb24(0xE8DEF8),
            on_secondary_container: rgb24(0x1D192B),

            tertiary: rgb24(0x7D5260),
            on_tertiary: rgb24(0xFFFFFF),
            tertiary_container: rgb24(0xFFD8E4),
            on_tertiary_container: rgb24(0x31111D),

            error: rgb24(0xB3261E),
            on_error: rgb24(0xFFFFFF),
            error_container: rgb24(0xF9DEDC),
            on_error_container: rgb24(0x410E0B),

            background: rgb24(0xFEF7FF),
            on_background: rgb24(0x1D1B20),

            surface: rgb24(0xFEF7FF),
            on_surface: rgb24(0x1D1B20),
            surface_variant: rgb24(0xE7E0EC),
            on_surface_variant: rgb24(0x49454F),
            inverse_surface: rgb24(0x322F35),
            inverse_on_surface: rgb24(0xF5EFF7),
            surface_tint: rgb24(0x6750A4),
            surface_dim: rgb24(0xDED8E1),
            surface_bright: rgb24(0xFEF7FF),
            surface_container_lowest: rgb24(0xFFFFFF),
            surface_container_low: rgb24(0xF7F2FA),
            surface_container: rgb24(0xF3EDF7),
            surface_container_high: rgb24(0xECE6F0),
            surface_container_highest: rgb24(0xE6E0E9),

            outline: rgb24(0x79747E),
            outline_variant: rgb24(0xCAC4D0),

            scrim: rgb24(0x000000),
            shadow: rgb24(0x000000),

            primary_fixed: rgb24(0xEADDFF),
            primary_fixed_dim: rgb24(0xD0BCFF),
            on_primary_fixed: rgb24(0x21005D),
            on_primary_fixed_variant: rgb24(0x4F378B),

            secondary_fixed: rgb24(0xE8DEF8),
            secondary_fixed_dim: rgb24(0xCCC2DC),
            on_secondary_fixed: rgb24(0x1D192B),
            on_secondary_fixed_variant: rgb24(0x4A4458),

            tertiary_fixed: rgb24(0xFFD8E4),
            tertiary_fixed_dim: rgb24(0xEFB8C8),
            on_tertiary_fixed: rgb24(0x31111D),
            on_tertiary_fixed_variant: rgb24(0x633B48),
        }
    }

    pub const fn dark() -> Self {
        Self {
            primary: rgb24(0xD0BCFF),
            on_primary: rgb24(0x381E72),
            primary_container: rgb24(0x4F378B),
            on_primary_container: rgb24(0xEADDFF),

            inverse_primary: rgb24(0x6750A4),

            secondary: rgb24(0xCCC2DC),
            on_secondary: rgb24(0x332D41),
            secondary_container: rgb24(0x4A4458),
            on_secondary_container: rgb24(0xE8DEF8),

            tertiary: rgb24(0xEFB8C8),
            on_tertiary: rgb24(0x492532),
            tertiary_container: rgb24(0x633B48),
            on_tertiary_container: rgb24(0xFFD8E4),

            error: rgb24(0xF2B8B5),
            on_error: rgb24(0x601410),
            error_container: rgb24(0x8C1D18),
            on_error_container: rgb24(0xF9DEDC),

            background: rgb24(0x141218),
            on_background: rgb24(0xE6E0E9),

            surface: rgb24(0x141218),
            on_surface: rgb24(0xE6E0E9),
            surface_variant: rgb24(0x49454F),
            on_surface_variant: rgb24(0xCAC4D0),
            inverse_surface: rgb24(0xE6E0E9),
            inverse_on_surface: rgb24(0x322F35),
            surface_tint: rgb24(0xD0BCFF),
            surface_dim: rgb24(0x141218),
            surface_bright: rgb24(0x3B383E),
            surface_container_lowest: rgb24(0x0F0D13),
            surface_container_low: rgb24(0x1D1B20),
            surface_container: rgb24(0x211F26),
            surface_container_high: rgb24(0x2B2930),
            surface_container_highest: rgb24(0x36343B),

            outline: rgb24(0x938F99),
            outline_variant: rgb24(0x49454F),

            scrim: rgb24(0x000000),
            shadow: rgb24(0x000000),

            primary_fixed: rgb24(0xEADDFF),
            primary_fixed_dim: rgb24(0xD0BCFF),
            on_primary_fixed: rgb24(0x21005D),
            on_primary_fixed_variant: rgb24(0x4F378B),

            secondary_fixed: rgb24(0xE8DEF8),
            secondary_fixed_dim: rgb24(0xCCC2DC),
            on_secondary_fixed: rgb24(0x1D192B),
            on_secondary_fixed_variant: rgb24(0x4A4458),

            tertiary_fixed: rgb24(0xFFD8E4),
            tertiary_fixed_dim: rgb24(0xEFB8C8),
            on_tertiary_fixed: rgb24(0x31111D),
            on_tertiary_fixed_variant: rgb24(0x633B48),
        }
    }
}

impl ColorRole {
    pub fn resolve(self, scheme: &ColorScheme) -> Color {
        match self {
            Self::Primary => scheme.primary,
            Self::OnPrimary => scheme.on_primary,
            Self::PrimaryContainer => scheme.primary_container,
            Self::OnPrimaryContainer => scheme.on_primary_container,

            Self::InversePrimary => scheme.inverse_primary,

            Self::Secondary => scheme.secondary,
            Self::OnSecondary => scheme.on_secondary,
            Self::SecondaryContainer => scheme.secondary_container,
            Self::OnSecondaryContainer => scheme.on_secondary_container,

            Self::Tertiary => scheme.tertiary,
            Self::OnTertiary => scheme.on_tertiary,
            Self::TertiaryContainer => scheme.tertiary_container,
            Self::OnTertiaryContainer => scheme.on_tertiary_container,

            Self::Error => scheme.error,
            Self::OnError => scheme.on_error,
            Self::ErrorContainer => scheme.error_container,
            Self::OnErrorContainer => scheme.on_error_container,

            Self::Background => scheme.background,
            Self::OnBackground => scheme.on_background,

            Self::Surface => scheme.surface,
            Self::OnSurface => scheme.on_surface,
            Self::SurfaceVariant => scheme.surface_variant,
            Self::OnSurfaceVariant => scheme.on_surface_variant,
            Self::InverseSurface => scheme.inverse_surface,
            Self::InverseOnSurface => scheme.inverse_on_surface,
            Self::SurfaceTint => scheme.surface_tint,
            Self::SurfaceDim => scheme.surface_dim,
            Self::SurfaceBright => scheme.surface_bright,
            Self::SurfaceContainerLowest => scheme.surface_container_lowest,
            Self::SurfaceContainerLow => scheme.surface_container_low,
            Self::SurfaceContainer => scheme.surface_container,
            Self::SurfaceContainerHigh => scheme.surface_container_high,
            Self::SurfaceContainerHighest => scheme.surface_container_highest,

            Self::Outline => scheme.outline,
            Self::OutlineVariant => scheme.outline_variant,

            Self::Scrim => scheme.scrim,
            Self::Shadow => scheme.shadow,

            Self::PrimaryFixed => scheme.primary_fixed,
            Self::PrimaryFixedDim => scheme.primary_fixed_dim,
            Self::OnPrimaryFixed => scheme.on_primary_fixed,
            Self::OnPrimaryFixedVariant => scheme.on_primary_fixed_variant,

            Self::SecondaryFixed => scheme.secondary_fixed,
            Self::SecondaryFixedDim => scheme.secondary_fixed_dim,
            Self::OnSecondaryFixed => scheme.on_secondary_fixed,
            Self::OnSecondaryFixedVariant => scheme.on_secondary_fixed_variant,

            Self::TertiaryFixed => scheme.tertiary_fixed,
            Self::TertiaryFixedDim => scheme.tertiary_fixed_dim,
            Self::OnTertiaryFixed => scheme.on_tertiary_fixed,
            Self::OnTertiaryFixedVariant => scheme.on_tertiary_fixed_variant,
        }
    }
}

impl Default for ColorScheme {
    fn default() -> Self {
        Self::light()
    }
}

impl ColorRole {
    pub(crate) fn resolve_or(self, fallback: Color) -> Color {
        super::MaterialTheme::active().map_or(fallback, |theme| self.resolve(&theme.color_scheme))
    }

    /// The content role supplied by a surface with this background role.
    pub fn content_role(self) -> Option<Self> {
        use ColorRole::*;
        Some(match self {
            Primary => OnPrimary,
            PrimaryContainer => OnPrimaryContainer,
            PrimaryFixed | PrimaryFixedDim => OnPrimaryFixed,

            Secondary => OnSecondary,
            SecondaryContainer => OnSecondaryContainer,
            SecondaryFixed | SecondaryFixedDim => OnSecondaryFixed,

            Tertiary => OnTertiary,
            TertiaryContainer => OnTertiaryContainer,
            TertiaryFixed | TertiaryFixedDim => OnTertiaryFixed,

            Error => OnError,
            ErrorContainer => OnErrorContainer,

            Background => OnBackground,

            SurfaceVariant => OnSurfaceVariant,
            InverseSurface => InverseOnSurface,
            Surface
            | SurfaceDim
            | SurfaceBright
            | SurfaceContainerLowest
            | SurfaceContainerLow
            | SurfaceContainer
            | SurfaceContainerHigh
            | SurfaceContainerHighest => OnSurface,

            _ => return None,
        })
    }
}
