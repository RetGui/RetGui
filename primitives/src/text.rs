use peniko::kurbo::{Affine, Line};

use crate::Brush;
use crate::geometry::Rectangle;

#[derive(Debug, Clone, Copy, Default)]
pub struct TextScroll {
    pub scroll_y: f32,
    pub scroll_height: f32,
}

impl TextScroll {
    pub fn new(scroll_y: f32, scroll_height: f32) -> Self {
        Self {
            scroll_y,
            scroll_height,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TextRender {
    pub lines: Vec<TextRenderLine>,
    pub cursor: Option<(Rectangle, Brush)>,
    pub override_brush: Option<Brush>,
}

#[derive(Clone, Debug)]
pub struct TextRenderLine {
    pub items: Vec<TextRenderItem>,
    pub selections: Vec<(Rectangle, Brush)>,
    pub backgrounds: Vec<(Rectangle, Brush)>,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

#[derive(Clone, Debug)]
pub struct TextRenderItem {
    pub brush: Brush,
    pub underline: Option<TextRenderItemLine>,
    pub strikethrough: Option<TextRenderItemLine>,
    pub glyph_transform: Option<Affine>,
    pub font_size: f32,
    pub normalized_coords: Vec<i16>,
    pub glyphs: Vec<TextRenderGlyph>,
    pub font: peniko::FontData,
}

#[derive(Clone, Debug)]
pub struct TextRenderItemLine {
    pub brush: Brush,
    pub line: Line,
    pub width: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct TextRenderGlyph {
    pub id: u32,
    pub x: f32,
    pub y: f32,
}
