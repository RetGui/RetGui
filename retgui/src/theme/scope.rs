use crate::Brush;
use crate::elements::ElementInternals;
use crate::style::Style;

use super::{ColorRole, MaterialTheme, TypographyRole};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct ThemeContext {
    color: ColorRole,
    typography: TypographyRole,
}

impl Default for ThemeContext {
    fn default() -> Self {
        Self {
            color: ColorRole::OnSurface,
            typography: TypographyRole::BodyLarge,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct ThemeScope {
    /// The parent's theme setting.
    inherited: ThemeContext,
    pub(crate) color: Option<ColorRole>,
    pub(crate) typography: Option<TypographyRole>,
    pub(crate) overrides: TextOverrides,
}

impl ThemeScope {
    pub(crate) fn context(&self, style: &Style) -> ThemeContext {
        let mut context = self.inherited;
        if let Some(color) = self
            .color
            .or_else(|| style.background_role.and_then(ColorRole::content_role))
        {
            context.color = color;
        }
        if let Some(typography) = self.typography {
            context.typography = typography;
        }
        context
    }
}

/// Stores the parent's theme setting.
pub(crate) fn inherit(element: &mut dyn ElementInternals, parent: &ThemeContext) {
    let scope = &mut element.element_data_mut().theme;
    if scope.inherited != *parent {
        scope.inherited = *parent;
        refresh(element);
    }
}

pub(crate) fn refresh<E: ElementInternals + ?Sized>(element: &mut E) {
    refresh_widget(element);
    let data = element.element_data();
    let context = data.theme.context(&data.style);
    for child in element.get_children() {
        inherit(&mut *child.inner.borrow_mut(), &context);
    }
}

pub(crate) fn refresh_widget<E: ElementInternals + ?Sized>(element: &mut E) {
    let Some(theme) = MaterialTheme::active() else { return };
    let data = element.element_data();
    let context = data.theme.context(&data.style);
    if data.style.themed_padding.is_some() {
        element.update_gummy_style();
    }
    element.apply_borders(element.element_data().applied_scale_factor);
    refresh_text(element, &context, &theme);
    element.on_theme_changed();
    element.request_window_redraw();
}

#[derive(Clone, Copy, Default)]
pub(crate) struct TextOverrides {
    pub(crate) family: bool,
    pub(crate) size: bool,
    pub(crate) weight: bool,
    pub(crate) style: bool,
    pub(crate) line_height: bool,
    pub(crate) letter_spacing: bool,
    pub(crate) color: bool,
    pub(crate) selection: bool,
    pub(crate) cursor: bool,
}

fn refresh_text<E: ElementInternals + ?Sized>(element: &mut E, context: &ThemeContext, theme: &MaterialTheme) {
    let local = element.element_data().theme.overrides;
    let Some(style) = element.text_style_mut() else { return };
    let metrics = context.typography.resolve(&theme.typography);
    if !local.family {
        style.font_family = metrics.font_family.clone();
    }
    if !local.size {
        style.font_size = metrics.font_size;
    }
    if !local.weight {
        style.font_weight = metrics.font_weight;
    }
    if !local.style {
        style.font_style = metrics.font_style;
    }
    if !local.line_height {
        style.line_height = if metrics.font_size > 0.0 {
            metrics.line_height / metrics.font_size
        } else {
            1.0
        };
    }
    if !local.letter_spacing {
        style.letter_spacing = metrics.letter_spacing;
    }
    if !local.color {
        style.text_brush = Brush::Color(context.color.resolve(&theme.color_scheme));
    }
    if !local.selection {
        style.selection_brush = Brush::Color(theme.color_scheme.primary.with_alpha(0.4));
    }
    if !local.cursor {
        style.cursor_brush = Some(Brush::Color(theme.color_scheme.primary));
    }
    element.on_text_style_changed();
    element.mark_dirty();
}
