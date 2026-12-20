use retgui_primitives::Color;
use retgui_primitives::brush::Brush;
use retgui_primitives::geometry::TrblRectangle;

use crate::style::box_shadow::BoxShadow;
use crate::style::*;
use crate::theme::{ColorRole, MaterialTheme, ShapeRole};

/// An enum of all styles.
#[derive(Clone, Debug)]
pub enum StyleVariant {
    BoxSizing(BoxSizing),
    Position(Position),
    Margin(TrblRectangle<Unit>),
    Padding(TrblRectangle<Unit>),
    Gap([Unit; 2]),
    Inset(TrblRectangle<Unit>),

    Width(Unit),
    MinWidth(Unit),
    MaxWidth(Unit),

    Height(Unit),
    MinHeight(Unit),
    MaxHeight(Unit),

    Display(Display),
    Wrap(FlexWrap),
    AlignItems(AlignItems),
    AlignSelf(AlignSelf),
    AlignContent(AlignContent),
    JustifyContent(JustifyContent),
    FlexDirection(FlexDirection),
    FlexGrow(f32),
    FlexShrink(f32),
    FlexBasis(Unit),
    Order(i32),
    FontFamily(String),

    BackgroundBrush(Brush),
    TextBrush(Brush),

    LineHeight(f32),
    FontSize(f32),
    FontWeight(FontWeight),
    FontStyle(FontStyle),
    TextAlign(TextAlign),
    Underline(Option<Underline>),

    Overflow([Overflow; 2]),

    BorderColor(TrblRectangle<Color>),
    BorderWidth(TrblRectangle<Unit>),
    BorderRadius([(f32, f32); 4]),
    OutlineColor(TrblRectangle<Color>),
    OutlineWidth(TrblRectangle<Unit>),

    ScrollbarBrush(ScrollbarColor),
    ScrollbarThumbMargin(TrblRectangle<f32>),
    ScrollbarThumbRadius([(f32, f32); 4]),
    ScrollbarWidth(f32),

    Overlay(bool),
    Visible(bool),
    SelectionBrush(Brush),
    CursorBrush(Option<Brush>),

    BoxShadows(Vec<BoxShadow>),
}

#[derive(Clone, Debug)]
pub struct Style {
    pub(crate) background_role: Option<ColorRole>,
    pub(crate) border_role: Option<ColorRole>,
    pub(crate) shape_role: Option<ShapeRole>,
    pub(crate) themed_padding: Option<TrblRectangle<Unit>>,
    box_sizing: StyleProperty<BoxSizing>,
    position: StyleProperty<Position>,
    margin: StyleProperty<TrblRectangle<Unit>>,
    padding: StyleProperty<TrblRectangle<Unit>>,
    gap: StyleProperty<[Unit; 2]>,
    inset: StyleProperty<TrblRectangle<Unit>>,

    width: StyleProperty<Unit>,
    min_width: StyleProperty<Unit>,
    max_width: StyleProperty<Unit>,

    height: StyleProperty<Unit>,
    min_height: StyleProperty<Unit>,
    max_height: StyleProperty<Unit>,

    display: StyleProperty<Display>,
    wrap: StyleProperty<FlexWrap>,
    align_items: StyleProperty<AlignItems>,
    align_self: StyleProperty<AlignSelf>,
    align_content: StyleProperty<AlignContent>,
    justify_content: StyleProperty<JustifyContent>,
    flex_direction: StyleProperty<FlexDirection>,
    flex_grow: StyleProperty<f32>,
    flex_shrink: StyleProperty<f32>,
    flex_basis: StyleProperty<Unit>,
    order: StyleProperty<i32>,

    background_brush: StyleProperty<Brush>,
    overflow: StyleProperty<[Overflow; 2]>,

    border_color: StyleProperty<TrblRectangle<Color>>,
    border_width: StyleProperty<TrblRectangle<Unit>>,
    border_radius: StyleProperty<[(f32, f32); 4]>,
    outline_color: StyleProperty<TrblRectangle<Color>>,
    outline_width: StyleProperty<TrblRectangle<Unit>>,

    scrollbar_brush: StyleProperty<ScrollbarColor>,
    scrollbar_thumb_margin: StyleProperty<TrblRectangle<f32>>,
    scrollbar_thumb_radius: StyleProperty<[(f32, f32); 4]>,
    scrollbar_width: StyleProperty<f32>,

    overlay: StyleProperty<bool>,
    visible: StyleProperty<bool>,

    box_shadows: StyleProperty<Vec<BoxShadow>>,

    /// Set to true anytime a setter is called.
    pub is_dirty: bool,
}
const SCROLLBAR_THUMB_MARGIN: TrblRectangle<f32> = if cfg!(any(target_os = "android", target_os = "ios")) {
    TrblRectangle::new(0.0, 0.0, 0.0, 0.0)
} else {
    TrblRectangle::new(1.0, 2.0, 1.0, 2.0)
};

impl Style {
    pub(crate) fn new() -> Self {
        Style {
            background_role: None,
            border_role: None,
            shape_role: None,
            themed_padding: None,
            is_dirty: true,
            box_sizing: StyleProperty::new(BoxSizing::BorderBox),
            position: StyleProperty::new(Position::Relative),
            margin: StyleProperty::new(TrblRectangle::new_all(Unit::Px(0.0))),
            padding: StyleProperty::new(TrblRectangle::new_all(Unit::Px(0.0))),
            gap: StyleProperty::new([Unit::Px(0.0), Unit::Px(0.0)]),
            inset: StyleProperty::new(TrblRectangle::new_all(Unit::Px(0.0))),
            width: StyleProperty::new(Unit::Auto),
            min_width: StyleProperty::new(Unit::Auto),
            max_width: StyleProperty::new(Unit::Auto),
            height: StyleProperty::new(Unit::Auto),
            min_height: StyleProperty::new(Unit::Auto),
            max_height: StyleProperty::new(Unit::Auto),
            display: StyleProperty::new(Display::Flex),
            wrap: StyleProperty::new(FlexWrap::default()),
            align_items: StyleProperty::new(AlignItems::default()),
            align_self: StyleProperty::new(AlignSelf::default()),
            align_content: StyleProperty::new(AlignContent::default()),
            justify_content: StyleProperty::new(JustifyContent::default()),
            flex_direction: StyleProperty::new(FlexDirection::Row),
            flex_grow: StyleProperty::new(0.0),
            flex_shrink: StyleProperty::new(1.0),
            flex_basis: StyleProperty::new(Unit::Auto),
            order: StyleProperty::new(0),
            background_brush: StyleProperty::new(Brush::Color(Color::TRANSPARENT)),
            overflow: StyleProperty::new([Overflow::default(); 2]),
            border_color: StyleProperty::new(TrblRectangle::new_all(Color::BLACK)),
            border_width: StyleProperty::new(TrblRectangle::new_all(Unit::Px(0.0))),
            border_radius: StyleProperty::new([(0.0, 0.0); 4]),
            outline_color: StyleProperty::new(TrblRectangle::new_all(Color::BLACK)),
            outline_width: StyleProperty::new(TrblRectangle::new_all(Unit::Px(0.0))),
            scrollbar_brush: StyleProperty::new(ScrollbarColor {
                thumb_color: Brush::Color(Color::from_rgb8(150, 150, 152)),
                track_color: Brush::Color(Color::TRANSPARENT),
            }),
            scrollbar_thumb_margin: StyleProperty::new(SCROLLBAR_THUMB_MARGIN),
            scrollbar_thumb_radius: StyleProperty::new([(10.0, 10.0); 4]),
            scrollbar_width: StyleProperty::new(if cfg!(any(target_os = "android", target_os = "ios")) {
                0.0
            } else {
                10.0
            }),
            overlay: StyleProperty::new(false),
            visible: StyleProperty::new(true),
            box_shadows: StyleProperty::new(Vec::new()),
        }
    }
}

impl Style {
    pub fn get_box_sizing(&self) -> BoxSizing {
        *self.box_sizing.get()
    }

    pub fn set_box_sizing(&mut self, val: BoxSizing) {
        self.is_dirty = true;
        self.box_sizing.set(val);
    }

    pub fn get_position(&self) -> Position {
        *self.position.get()
    }

    pub fn set_position(&mut self, val: Position) {
        self.is_dirty = true;
        self.position.set(val);
    }

    pub fn get_margin(&self) -> TrblRectangle<Unit> {
        *self.margin.get()
    }

    pub fn set_margin(&mut self, val: TrblRectangle<Unit>) {
        self.is_dirty = true;
        self.margin.set(val);
    }

    pub fn get_padding(&self) -> TrblRectangle<Unit> {
        if MaterialTheme::active().is_some() && let Some(padding) = self.themed_padding {
            padding
        } else {
            *self.padding.get()
        }
    }

    pub fn set_padding(&mut self, val: TrblRectangle<Unit>) {
        self.themed_padding = None;
        self.is_dirty = true;
        self.padding.set(val);
    }

    pub fn get_gap(&self) -> [Unit; 2] {
        *self.gap.get()
    }

    pub fn set_gap(&mut self, val: [Unit; 2]) {
        self.is_dirty = true;
        self.gap.set(val);
    }

    pub fn get_inset(&self) -> TrblRectangle<Unit> {
        *self.inset.get()
    }

    pub fn set_inset(&mut self, val: TrblRectangle<Unit>) {
        self.is_dirty = true;
        self.inset.set(val);
    }

    pub fn get_width(&self) -> Unit {
        *self.width.get()
    }

    pub fn set_width(&mut self, val: Unit) {
        self.is_dirty = true;
        self.width.set(val);
    }

    pub fn get_min_width(&self) -> Unit {
        *self.min_width.get()
    }

    pub fn set_min_width(&mut self, val: Unit) {
        self.is_dirty = true;
        self.min_width.set(val);
    }

    pub fn get_max_width(&self) -> Unit {
        *self.max_width.get()
    }

    pub fn set_max_width(&mut self, val: Unit) {
        self.is_dirty = true;
        self.max_width.set(val);
    }

    pub fn get_height(&self) -> Unit {
        *self.height.get()
    }

    pub fn set_height(&mut self, val: Unit) {
        self.is_dirty = true;
        self.height.set(val);
    }

    pub fn get_min_height(&self) -> Unit {
        *self.min_height.get()
    }

    pub fn set_min_height(&mut self, val: Unit) {
        self.is_dirty = true;
        self.min_height.set(val);
    }

    pub fn get_max_height(&self) -> Unit {
        *self.max_height.get()
    }

    pub fn set_max_height(&mut self, val: Unit) {
        self.is_dirty = true;
        self.max_height.set(val);
    }

    pub fn get_display(&self) -> Display {
        *self.display.get()
    }

    pub fn set_display(&mut self, val: Display) {
        self.is_dirty = true;
        self.display.set(val);
    }

    pub fn get_wrap(&self) -> FlexWrap {
        *self.wrap.get()
    }

    pub fn set_wrap(&mut self, val: FlexWrap) {
        self.is_dirty = true;
        self.wrap.set(val);
    }

    pub fn get_align_items(&self) -> AlignItems {
        *self.align_items.get()
    }

    pub fn set_align_items(&mut self, val: AlignItems) {
        self.is_dirty = true;
        self.align_items.set(val);
    }

    pub fn get_align_self(&self) -> AlignSelf {
        *self.align_self.get()
    }

    pub fn set_align_self(&mut self, val: AlignSelf) {
        self.is_dirty = true;
        self.align_self.set(val);
    }

    pub fn get_align_content(&self) -> AlignContent {
        *self.align_content.get()
    }

    pub fn set_align_content(&mut self, val: AlignContent) {
        self.is_dirty = true;
        self.align_content.set(val);
    }

    pub fn get_justify_content(&self) -> JustifyContent {
        *self.justify_content.get()
    }

    pub fn set_justify_content(&mut self, val: JustifyContent) {
        self.is_dirty = true;
        self.justify_content.set(val);
    }

    pub fn get_flex_direction(&self) -> FlexDirection {
        *self.flex_direction.get()
    }

    pub fn set_flex_direction(&mut self, val: FlexDirection) {
        self.is_dirty = true;
        self.flex_direction.set(val);
    }

    pub fn get_flex_grow(&self) -> f32 {
        *self.flex_grow.get()
    }

    pub fn set_flex_grow(&mut self, val: f32) {
        self.is_dirty = true;
        self.flex_grow.set(val);
    }

    pub fn get_flex_shrink(&self) -> f32 {
        *self.flex_shrink.get()
    }

    pub fn set_flex_shrink(&mut self, val: f32) {
        self.is_dirty = true;
        self.flex_shrink.set(val);
    }

    pub fn get_flex_basis(&self) -> Unit {
        *self.flex_basis.get()
    }

    pub fn set_flex_basis(&mut self, val: Unit) {
        self.is_dirty = true;
        self.flex_basis.set(val);
    }

    pub fn get_order(&self) -> i32 {
        *self.order.get()
    }

    pub fn set_order(&mut self, val: i32) {
        self.is_dirty = true;
        self.order.set(val);
    }

    pub fn get_background_brush(&self) -> Brush {
        match (MaterialTheme::active(), self.background_role) {
            (Some(theme), Some(role)) => Brush::Color(role.resolve(&theme.color_scheme)),
            _ => self.background_brush.get().clone(),
        }
    }

    pub fn set_background_brush(&mut self, val: Brush) {
        self.background_role = None;
        self.is_dirty = true;
        self.background_brush.set(val);
    }

    pub fn get_overflow(&self) -> [Overflow; 2] {
        *self.overflow.get()
    }

    pub fn set_overflow(&mut self, val: [Overflow; 2]) {
        self.is_dirty = true;
        self.overflow.set(val);
    }

    pub fn get_border_color(&self) -> TrblRectangle<Color> {
        match (MaterialTheme::active(), self.border_role) {
            (Some(theme), Some(role)) => TrblRectangle::new_all(role.resolve(&theme.color_scheme)),
            _ => *self.border_color.get(),
        }
    }

    pub fn set_border_color(&mut self, val: TrblRectangle<Color>) {
        self.border_role = None;
        self.is_dirty = true;
        self.border_color.set(val);
    }

    pub fn get_border_width(&self) -> TrblRectangle<Unit> {
        *self.border_width.get()
    }

    pub fn set_border_width(&mut self, val: TrblRectangle<Unit>) {
        self.is_dirty = true;
        self.border_width.set(val);
    }

    pub fn get_border_radius(&self) -> [(f32, f32); 4] {
        match (MaterialTheme::active(), self.shape_role) {
            (Some(theme), Some(role)) => role.resolve(&theme.shapes).radii(),
            _ => *self.border_radius.get(),
        }
    }

    pub fn set_border_radius(&mut self, val: [(f32, f32); 4]) {
        self.shape_role = None;
        self.is_dirty = true;
        self.border_radius.set(val);
    }

    pub fn get_outline_color(&self) -> TrblRectangle<Color> {
        *self.outline_color.get()
    }

    pub fn set_outline_color(&mut self, val: TrblRectangle<Color>) {
        self.outline_color.set(val);
    }

    pub fn get_outline_width(&self) -> TrblRectangle<Unit> {
        *self.outline_width.get()
    }

    pub(crate) fn get_outline_width_px(&self) -> TrblRectangle<f32> {
        let width = self.get_outline_width();
        TrblRectangle::new(
            outline_unit_to_px(width.top),
            outline_unit_to_px(width.right),
            outline_unit_to_px(width.bottom),
            outline_unit_to_px(width.left),
        )
    }

    pub fn set_outline_width(&mut self, val: TrblRectangle<Unit>) {
        self.outline_width.set(val);
    }

    pub fn get_scrollbar_brush(&self) -> ScrollbarColor {
        self.scrollbar_brush.get().clone()
    }

    pub fn set_scrollbar_brush(&mut self, val: ScrollbarColor) {
        self.is_dirty = true;
        self.scrollbar_brush.set(val);
    }

    pub fn get_scrollbar_thumb_margin(&self) -> TrblRectangle<f32> {
        *self.scrollbar_thumb_margin.get()
    }

    pub fn set_scrollbar_thumb_margin(&mut self, val: TrblRectangle<f32>) {
        self.is_dirty = true;
        self.scrollbar_thumb_margin.set(val);
    }

    pub fn get_scrollbar_thumb_radius(&self) -> [(f32, f32); 4] {
        *self.scrollbar_thumb_radius.get()
    }

    pub fn set_scrollbar_thumb_radius(&mut self, val: [(f32, f32); 4]) {
        self.is_dirty = true;
        self.scrollbar_thumb_radius.set(val);
    }

    pub fn get_scrollbar_width(&self) -> f32 {
        *self.scrollbar_width.get()
    }

    pub fn set_scrollbar_width(&mut self, val: f32) {
        self.is_dirty = true;
        self.scrollbar_width.set(val);
    }

    pub fn get_overlay(&self) -> bool {
        *self.overlay.get()
    }

    pub fn set_overlay(&mut self, val: bool) {
        self.is_dirty = true;
        self.overlay.set(val);
    }

    pub fn get_visible(&self) -> bool {
        *self.visible.get()
    }

    pub fn set_visible(&mut self, val: bool) {
        self.is_dirty = true;
        self.visible.set(val);
    }

    pub fn get_box_shadows(&self) -> &[BoxShadow] {
        self.box_shadows.get()
    }

    pub fn set_box_shadows(&mut self, box_shadows: Vec<BoxShadow>) {
        self.box_shadows = StyleProperty::new(box_shadows)
    }
}

fn outline_unit_to_px(unit: Unit) -> f32 {
    match unit {
        Unit::Px(value) => value.max(0.0),
        _ => 0.0,
    }
}

impl Style {
    pub fn has_border(&self) -> bool {
        self.border_width.is_dirty() || self.border_radius.is_dirty() || self.border_color.is_dirty()
            || (MaterialTheme::active().is_some() && self.shape_role.is_some())
    }
}

pub(crate) const DEFAULT_FONT_SIZE: f32 = 16.0;
pub(crate) const DEFAULT_LINE_HEIGHT: f32 = 1.2;

#[derive(Clone, Debug)]
pub struct TextStyle {
    /// An empty name selects the system UI font.
    pub font_family: String,
    pub font_size: f32,
    /// Line height as a multiple of the font size.
    pub line_height: f32,
    /// Additional spacing between glyphs, in logical pixels.
    pub letter_spacing: f32,
    pub font_weight: FontWeight,
    pub font_style: FontStyle,
    pub text_align: TextAlign,
    pub underline: Option<Underline>,
    pub text_brush: Brush,
    pub selection_brush: Brush,
    pub cursor_brush: Option<Brush>,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_family: String::new(),
            font_size: DEFAULT_FONT_SIZE,
            line_height: DEFAULT_LINE_HEIGHT,
            letter_spacing: 0.0,
            font_weight: FontWeight::default(),
            font_style: FontStyle::default(),
            text_align: TextAlign::default(),
            underline: None,
            text_brush: Brush::Color(Color::BLACK),
            selection_brush: Brush::Color(Color::from_rgb8(0, 120, 215)),
            cursor_brush: None,
        }
    }
}

impl TextStyle {
    pub fn to_text_style(&self) -> parley::TextStyle<'_, '_, Brush> {
        let font_style = match self.font_style {
            FontStyle::Normal => parley::FontStyle::Normal,
            FontStyle::Italic => parley::FontStyle::Italic,
            FontStyle::Oblique => parley::FontStyle::Oblique(None),
        };
        let underline = self.underline.as_ref();
        parley::TextStyle {
            font_family: parley_font_family(&self.font_family),
            font_size: self.font_size,
            font_weight: parley::FontWeight::new(self.font_weight.0 as f32),
            font_style,
            line_height: parley::LineHeight::FontSizeRelative(self.line_height),
            letter_spacing: self.letter_spacing,
            brush: self.text_brush.clone(),
            has_underline: underline.is_some(),
            underline_offset: underline.and_then(|u| u.offset),
            underline_size: underline.and_then(|u| u.thickness),
            underline_brush: underline.map(|u| u.brush.clone()),
            ..Default::default()
        }
    }

    pub fn add_styles_to_style_set(&self, style_set: &mut parley::StyleSet<Brush>) {
        let style = self.to_text_style();
        style_set.insert(parley::StyleProperty::FontFamily(style.font_family.into_owned()));
        style_set.insert(parley::StyleProperty::FontSize(style.font_size));
        style_set.insert(parley::StyleProperty::FontStyle(style.font_style));
        style_set.insert(parley::StyleProperty::FontWeight(style.font_weight));
        style_set.insert(parley::StyleProperty::Brush(style.brush));
        style_set.insert(parley::StyleProperty::LineHeight(style.line_height));
        style_set.insert(parley::StyleProperty::LetterSpacing(style.letter_spacing));
        style_set.insert(parley::StyleProperty::Underline(style.has_underline));
        style_set.insert(parley::StyleProperty::UnderlineBrush(style.underline_brush));
        style_set.insert(parley::StyleProperty::UnderlineOffset(style.underline_offset));
        style_set.insert(parley::StyleProperty::UnderlineSize(style.underline_size));
    }
}
