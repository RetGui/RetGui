use std::sync::Arc;

pub use crate::paint::Paint;
use crate::text::{TextRender, TextScroll};
pub use peniko::Fill;
pub use peniko::kurbo::{Cap, Join, Stroke};

use crate::Color;
use crate::geometry::{Circle, Point, Rectangle};
use peniko::kurbo::{Affine, BezPath, Rect, Shape};

#[derive(Clone, Debug, PartialEq)]
pub enum DrawShape {
    Rect(Rect),
    Circle(Circle),
    Path(BezPath),
}

impl From<Rectangle> for DrawShape {
    #[inline]
    fn from(rect: Rectangle) -> Self {
        Self::Rect(rect.to_kurbo())
    }
}

impl From<Rect> for DrawShape {
    fn from(rect: Rect) -> Self {
        Self::Rect(rect)
    }
}

impl From<Circle> for DrawShape {
    fn from(circle: Circle) -> Self {
        Self::Circle(circle)
    }
}

impl From<BezPath> for DrawShape {
    fn from(path: BezPath) -> Self {
        Self::Path(path)
    }
}

impl DrawShape {
    #[inline]
    pub fn bounds(&self) -> Rect {
        match self {
            Self::Rect(rect) => rect.abs(),
            Self::Circle(circle) => circle.bounding_box().to_kurbo(),
            Self::Path(path) => path.bounding_box(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FillDraw {
    pub shape: DrawShape,
    pub paint: Paint,
    pub transform: Affine,
    pub fill_rule: Fill,
    pub aliasing_threshold: Option<u8>,
}

impl FillDraw {
    pub fn new(shape: impl Into<DrawShape>, paint: impl Into<Paint>) -> Self {
        Self {
            shape: shape.into(),
            paint: paint.into(),
            transform: Affine::IDENTITY,
            fill_rule: Fill::NonZero,
            aliasing_threshold: None,
        }
    }

    #[must_use]
    pub fn with_transform(mut self, transform: Affine) -> Self {
        self.transform = transform;
        self
    }

    #[must_use]
    pub fn with_fill_rule(mut self, fill_rule: Fill) -> Self {
        self.fill_rule = fill_rule;
        self
    }

    #[must_use]
    pub fn with_aliasing_threshold(mut self, threshold: u8) -> Self {
        self.aliasing_threshold = Some(threshold);
        self
    }
}

#[derive(Clone, Debug)]
pub struct StrokeDraw {
    pub shape: DrawShape,
    pub stroke: Stroke,
    pub paint: Paint,
    pub transform: Affine,
    pub aliasing_threshold: Option<u8>,
}

impl StrokeDraw {
    pub fn new(shape: impl Into<DrawShape>, stroke: Stroke, paint: impl Into<Paint>) -> Self {
        Self {
            shape: shape.into(),
            stroke,
            paint: paint.into(),
            transform: Affine::IDENTITY,
            aliasing_threshold: None,
        }
    }

    #[must_use]
    pub fn with_transform(mut self, transform: Affine) -> Self {
        self.transform = transform;
        self
    }

    #[must_use]
    pub fn with_aliasing_threshold(mut self, threshold: u8) -> Self {
        self.aliasing_threshold = Some(threshold);
        self
    }

    pub fn cull_bounds(&self) -> Rect {
        let mut reach = 1.0_f64;
        if self.stroke.start_cap == Cap::Square || self.stroke.end_cap == Cap::Square {
            reach = std::f64::consts::SQRT_2;
        }
        if self.stroke.join == Join::Miter {
            reach = reach.max(self.stroke.miter_limit);
        }
        self.shape.bounds().inset(reach * self.stroke.width.abs() * 0.5)
    }
}

#[derive(Clone, Debug)]
pub struct BoxShadowDraw {
    pub inset: bool,
    pub outline: BezPath,
    pub path: BezPath,
    pub blur_radius: f64,
    pub color: Color,
    pub border_box: Rectangle,
    pub transform: Affine,
}

#[derive(Clone, Debug)]
pub struct TextDraw {
    pub data: Arc<TextRender>,
    pub viewport: Rectangle,
    pub origin: Option<Point>,
    pub text_scroll: Option<TextScroll>,
    pub show_cursor: bool,
    pub use_glyph_cache: bool,
    pub transform: Affine,
}

impl TextDraw {
    pub fn new(data: &Arc<TextRender>, viewport: Rectangle) -> Self {
        Self {
            data: Arc::clone(data),
            viewport,
            origin: None,
            text_scroll: None,
            show_cursor: false,
            use_glyph_cache: true,
            transform: Affine::IDENTITY,
        }
    }

    #[must_use]
    pub fn with_origin(mut self, origin: Point) -> Self {
        self.origin = Some(origin);
        self
    }

    #[must_use]
    pub fn with_scroll(mut self, scroll: Option<TextScroll>) -> Self {
        self.text_scroll = scroll;
        self
    }

    #[must_use]
    pub fn with_cursor(mut self, show_cursor: bool) -> Self {
        self.show_cursor = show_cursor;
        self
    }

    #[must_use]
    pub fn with_glyph_cache(mut self, use_glyph_cache: bool) -> Self {
        self.use_glyph_cache = use_glyph_cache;
        self
    }

    #[must_use]
    pub fn with_transform(mut self, transform: Affine) -> Self {
        self.transform = transform;
        self
    }
}
