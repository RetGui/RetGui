use dpi;

use kurbo::Affine;

use crate::NonNegativeF32;
use crate::geometry::{ElementBox, Point};

/// A structure representing a rectangle in 2D space. Width and height are non-negative.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rectangle {
    /// The x-coordinate of the top-left corner of the rectangle.
    x: f32,
    /// The y-coordinate of the top-left corner of the rectangle.
    y: f32,
    /// The width of the rectangle.
    width: f32,
    /// The height of the rectangle.
    height: f32,
}

impl Rectangle {
    /// Checks if the rectangle contains a given point.
    ///
    /// # Arguments
    ///
    /// * `point` - A reference to a `Point` to check.
    ///
    /// # Returns
    ///
    /// `true` if the rectangle contains the point, `false` otherwise.
    #[inline(always)]
    pub fn contains(&self, point: &Point) -> bool {
        self.width > 0.0
            && self.height > 0.0
            && point.x as f32 >= self.left()
            && point.x as f32 <= self.right()
            && point.y as f32 >= self.top()
            && point.y as f32 <= self.bottom()
    }

    pub fn scale(&self, scale_factor: f64) -> Self {
        let scale = |value| dpi::PhysicalUnit::from_logical::<f32, f32>(value, scale_factor).0;
        Self::new(
            scale(self.x),
            scale(self.y),
            NonNegativeF32::new(scale(self.width)).expect("scaled width must be non-negative"),
            NonNegativeF32::new(scale(self.height)).expect("scaled height must be non-negative"),
        )
    }
}

impl Rectangle {
    /// Creates a new `Rectangle` with the given position and size.
    ///
    /// # Arguments
    ///
    /// * `x` - The x-coordinate of the top-left corner of the rectangle.
    /// * `y` - The y-coordinate of the top-left corner of the rectangle.
    /// * `width` - The width of the rectangle.
    /// * `height` - The height of the rectangle.
    ///
    /// # Returns
    ///
    /// A `Rectangle` instance with the specified position and size.
    #[inline]
    pub const fn new(x: f32, y: f32, width: NonNegativeF32, height: NonNegativeF32) -> Self {
        Self {
            x,
            y,
            width: width.get(),
            height: height.get(),
        }
    }

    pub(super) fn from_border_box(element: &ElementBox) -> Self {
        let size = element.size();
        Self {
            x: element.position.x as f32,
            y: element.position.y as f32,
            width: size.width,
            height: size.height,
        }
    }

    pub(crate) fn from_signed_size(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self::new(
            if width < 0.0 { x + width } else { x },
            if height < 0.0 { y + height } else { y },
            NonNegativeF32::new(width.abs()).unwrap(),
            NonNegativeF32::new(height.abs()).unwrap(),
        )
    }

    #[inline(always)]
    pub const fn x(&self) -> f32 {
        self.x
    }

    #[inline(always)]
    pub const fn y(&self) -> f32 {
        self.y
    }

    #[inline(always)]
    pub const fn width(&self) -> f32 {
        self.width
    }

    #[inline(always)]
    pub const fn height(&self) -> f32 {
        self.height
    }

    #[inline(always)]
    pub fn set_x(&mut self, x: f32) {
        self.x = x;
    }

    #[inline(always)]
    pub fn set_y(&mut self, y: f32) {
        self.y = y;
    }

    #[inline(always)]
    pub fn set_width(&mut self, width: NonNegativeF32) {
        self.width = width.get();
    }

    #[inline(always)]
    pub fn set_height(&mut self, height: NonNegativeF32) {
        self.height = height.get();
    }

    /// Returns the position of the top-left corner of the rectangle.
    #[inline(always)]
    pub fn position(&self) -> Point {
        Point::new(self.x as f64, self.y as f64)
    }

    /// Returns the y-coordinate of the top edge of the rectangle.
    #[inline(always)]
    pub fn top(&self) -> f32 {
        self.y
    }

    /// Returns the x-coordinate of the right edge of the rectangle.
    #[inline(always)]
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    /// Returns the y-coordinate of the bottom edge of the rectangle.
    #[inline(always)]
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// Returns the x-coordinate of the left edge of the rectangle.
    #[inline(always)]
    pub fn left(&self) -> f32 {
        self.x
    }

    pub fn to_kurbo(&self) -> kurbo::Rect {
        kurbo::Rect::new(self.x as f64, self.y as f64, self.right() as f64, self.bottom() as f64)
    }

    pub fn from_kurbo(rect: kurbo::Rect) -> Self {
        let rect = rect.abs();
        Self::new(
            rect.x0 as f32,
            rect.y0 as f32,
            NonNegativeF32::new(rect.width() as f32).unwrap(),
            NonNegativeF32::new(rect.height() as f32).unwrap(),
        )
    }

    pub fn intersection(&self, other: &Rectangle) -> Option<Rectangle> {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = self.right().min(other.right());
        let y1 = self.bottom().min(other.bottom());

        if x0 < x1 && y0 < y1 {
            let width = NonNegativeF32::new(x1 - x0)?;
            let height = NonNegativeF32::new(y1 - y0)?;
            Some(Self::new(x0, y0, width, height))
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn intersects(&self, other: &Rectangle) -> bool {
        self.intersection(other).is_some()
    }

    pub fn apply_transform(&self, transform: Affine) -> Self {
        Self::from_kurbo(transform.transform_rect_bbox(self.to_kurbo()))
    }

    pub fn expand(&self, radius: f32) -> Self {
        let dx = radius.max(-self.width * 0.5);
        let dy = radius.max(-self.height * 0.5);
        Self::from_signed_size(self.x - dx, self.y - dy, self.width + 2.0 * dx, self.height + 2.0 * dy)
    }
}

/*impl From<gummy::Rect<f32>> for Rectangle {
    fn from(rect: gummy::Rect<f32>) -> Self {
        Rectangle {
            x: rect.left,
            y: rect.top,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
        }
    }
}

impl From<parley::Rect> for Rectangle {
    fn from(rect: parley::Rect) -> Self {
        Rectangle {
            x: rect.x0 as f32,
            y: rect.y0 as f32,
            width: (rect.x1 - rect.x0) as f32,
            height: (rect.y1 - rect.y0) as f32,
        }
    }
}
*/
