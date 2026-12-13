use dpi;

use crate::NonNegativeF32;
use crate::geometry::{Point, Rectangle};

/// A structure representing a circle in 2D space.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Circle {
    /// The center x-coordinate of the circle.
    x: f32,
    /// The center y-coordinate of the circle.
    y: f32,
    /// The radius of the circle..
    radius: NonNegativeF32,
}

impl Circle {
    /// Checks if the circle contains a given point.
    ///
    /// # Arguments
    ///
    /// * `point` - A reference to a `Point` to check.
    ///
    /// # Returns
    ///
    /// `true` if the circle contains the point, `false` otherwise.
    #[inline(always)]
    pub fn contains(&self, point: &Point) -> bool {
        let dx = point.x - self.x as f64;
        let dy = point.y - self.y as f64;
        let radius = self.radius.get() as f64;
        dx * dx + dy * dy < radius * radius
    }

    pub fn scale(&self, scale_factor: f64) -> Self {
        let scale = |value| dpi::PhysicalUnit::from_logical::<f32, f32>(value, scale_factor).0;
        Self::new(
            scale(self.x),
            scale(self.y),
            NonNegativeF32::new(scale(self.radius.get())).expect("scaled radius must be non-negative"),
        )
    }

    /// Creates a new `Circle` with the given position and size.
    ///
    /// # Arguments
    ///
    /// * `x` - The x-coordinate of the top-left corner of the circle.
    /// * `y` - The y-coordinate of the top-left corner of the circle.
    /// * `radius` - The radius of the circle.
    ///
    /// # Returns
    ///
    /// A `Circle` instance with the specified position and size.
    pub fn new(x: f32, y: f32, radius: NonNegativeF32) -> Self {
        Circle { x, y, radius }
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
    pub const fn radius(&self) -> NonNegativeF32 {
        self.radius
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
    pub fn set_radius(&mut self, radius: NonNegativeF32) {
        self.radius = radius;
    }

    /// Returns the position of the top-left corner of the circle.
    #[inline(always)]
    pub fn position(&self) -> Point {
        Point::new(self.x as f64, self.y as f64)
    }

    pub fn to_kurbo(&self) -> kurbo::Circle {
        kurbo::Circle::new((self.x as f64, self.y as f64), self.radius.get() as f64)
    }

    pub fn from_kurbo(circle: kurbo::Circle) -> Self {
        Circle {
            x: circle.center.x as f32,
            y: circle.center.y as f32,
            radius: NonNegativeF32::new(circle.radius.abs() as f32).unwrap(),
        }
    }

    #[inline(always)]
    pub fn intersects(&self, other: &Circle) -> bool {
        let radii = self.radius.get() + other.radius.get();
        (other.x - self.x) * (other.x - self.x) + (other.y - self.y) * (other.y - self.y) < radii * radii
    }

    pub fn bounding_box(&self) -> Rectangle {
        let radius = self.radius.get();
        let diameter = NonNegativeF32::new(radius * 2.0).unwrap();
        Rectangle::new(self.x - radius, self.y - radius, diameter, diameter)
    }

    #[inline(always)]
    pub fn intersects_rect(&self, other: &Rectangle) -> bool {
        self.bounding_box().intersects(other)
    }

    pub fn expand(&self, delta: f32) -> Self {
        let radius = NonNegativeF32::new(self.radius.get() + delta).expect("expanded radius must be non-negative");
        Self::new(self.x, self.y, radius)
    }
}
