//! Displays an TinyVg.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use peniko::Color;
use peniko::color::AlphaColor;
use peniko::kurbo::{self, Stroke, StrokeOpts};

use craft_primitives::brush::Brush;
use craft_primitives::geometry::{Affine, BezPath, Point, Rectangle, TOLERANCE};
use craft_primitives::gradient::{ColorStop, Gradient};

use craft_renderer::RenderList;

use craft_resource_manager::resource_type::ResourceType;
use craft_resource_manager::{ResourceId, ResourceManager};

use tinyvg_rs::TinyVg as TinyVgData;
use tinyvg_rs::color_table::{ColorTable, RgbaF32};
use tinyvg_rs::commands::{DrawCommand, Path, PathCommand, Point as TinyVgPoint, Rectangle as TinyVgRectangle, Style};
use tinyvg_rs::common::Unit;

use crate::app::{GUMMY_TREE, PENDING_RESOURCES};
use crate::elements::element_data::ElementData;
use crate::elements::internal_helpers::apply_generic_leaf_layout;
use crate::elements::traits::clone_element;
use crate::elements::{AsElement, DynElement, Element, ElementInternals};
use crate::layout::GummyTree;
use crate::layout::layout_context::{LayoutContext, TinyVgContext};
use crate::text::text_context::TextContext;

/// Displays an TinyVg.
#[derive(Clone)]
pub struct TinyVg {
    pub(crate) inner: Rc<RefCell<TinyVgInner>>,
}

/// Holds a non-owning reference to a [`TinyVg`] element.
#[derive(Clone, Debug)]
pub struct WeakTinyVg {
    inner: Weak<RefCell<TinyVgInner>>,
}

impl WeakTinyVg {
    /// Attempts to upgrade to a [`TinyVg`] element.
    ///
    /// Returns `None` if the element has already been dropped.
    pub fn upgrade(&self) -> Option<TinyVg> {
        self.inner.upgrade().map(|inner| TinyVg { inner })
    }
}

#[derive(Clone)]
pub(crate) struct TinyVgInner {
    is_tiny_vg_dirty: bool,
    tint: Option<Color>,
    resource_id: ResourceId,
    element_data: ElementData,
}

impl crate::elements::ElementData for TinyVgInner {
    fn element_data(&self) -> &ElementData {
        &self.element_data
    }

    fn element_data_mut(&mut self) -> &mut ElementData {
        &mut self.element_data
    }
}

impl Element for TinyVg {}

impl Drop for TinyVgInner {
    fn drop(&mut self) {
        ElementInternals::drop(self)
    }
}

impl AsElement for TinyVg {
    fn with<R>(&self, callback: impl FnOnce(&dyn ElementInternals) -> R) -> R {
        callback(&*self.inner.borrow())
    }

    fn with_mut<R>(&self, callback: impl FnOnce(&mut dyn ElementInternals) -> R) -> R {
        callback(&mut *self.inner.borrow_mut())
    }
}

impl ElementInternals for TinyVgInner {
    fn set_text_brush(&mut self, brush: Brush) {
        self.element_data.theme.color = None;
        self.tint = match brush {
            Brush::Color(color) if color != Color::TRANSPARENT => Some(color),
            _ => None,
        };
        self.request_window_redraw();
    }

    fn deep_clone(&self) -> DynElement {
        DynElement::new(clone_element::<Self, _>(self, |_, _| None))
    }

    fn apply_layout(
        &mut self,
        gummy_tree: &mut GummyTree,
        z_index: &mut u32,
        _text_context: &mut TextContext,
        scale_factor: f64,
    ) {
        apply_generic_leaf_layout(self, gummy_tree, z_index, scale_factor);
    }

    fn draw(
        &mut self,
        render_list: &mut RenderList,
        resource_manager: Arc<ResourceManager>,
        scale_factor: f64,
        _text_context: &mut TextContext,
    ) {
        if !self.is_visible() {
            return;
        }

        self.maybe_start_overlay(render_list);
        self.add_hit_testable(render_list, true, scale_factor);
        // We draw the borders before we start any layers, so that we don't clip the borders.
        self.draw_borders(render_list, scale_factor);
        let content_rectangle = self.element_data.layout.local_box().content_rectangle();
        let tint = match (crate::theme::MaterialTheme::active(), self.element_data.theme.color) {
            (Some(theme), Some(role)) => Some(role.resolve(&theme.color_scheme)),
            _ => self.tint,
        };
        Self::draw_tiny_vg(
            render_list,
            content_rectangle.scale(scale_factor),
            &resource_manager,
            self.resource_id.clone(),
            &tint,
        );
        self.maybe_end_overlay(render_list);
    }
}

impl TinyVg {
    /// Creates a new [`WeakTinyVg`] reference to this element.
    pub fn downgrade(&self) -> WeakTinyVg {
        WeakTinyVg {
            inner: Rc::downgrade(&self.inner),
        }
    }

    pub fn new(resource_id: ResourceId) -> Self {
        let inner = Rc::new_cyclic(|me: &Weak<RefCell<TinyVgInner>>| {
            RefCell::new(TinyVgInner {
                is_tiny_vg_dirty: false,
                tint: None,
                resource_id: resource_id.clone(),
                element_data: ElementData::new(me.clone(), false),
            })
        });
        let layout_context = Some(LayoutContext::TinyVg(TinyVgContext::new(resource_id.clone())));
        inner.borrow_mut().element_data.create_layout_node(layout_context);
        inner.borrow_mut().element_data.set_accessibility_role(issho::Role::Image);

        PENDING_RESOURCES.with_borrow_mut(|pending_resources| {
            pending_resources.push_back((resource_id, ResourceType::TinyVg));
        });

        Self { inner }
    }

    pub fn dummy() -> Self {
        let inner = Rc::new_cyclic(|me: &Weak<RefCell<TinyVgInner>>| {
            RefCell::new(TinyVgInner {
                is_tiny_vg_dirty: false,
                tint: None,
                resource_id: ResourceId::DUMMY,
                element_data: ElementData::new(me.clone(), false),
            })
        });
        let layout_context = Some(LayoutContext::TinyVg(TinyVgContext::new(ResourceId::DUMMY)));
        inner.borrow_mut().element_data.create_layout_node(layout_context);
        inner.borrow_mut().element_data.set_accessibility_role(issho::Role::Image);

        Self { inner }
    }

    pub fn set_decorative(&self, decorative: bool) {
        self.set_accessibility_hidden(decorative);
    }

    pub fn is_decorative(&self) -> bool {
        self.is_accessibility_hidden()
    }

    pub fn set_resource_id(&self, resource_id: ResourceId) {
        self.inner.borrow_mut().set_resource_id(resource_id);
    }

    pub fn get_resource_id(&self) -> ResourceId {
        self.inner.borrow().get_resource_id().clone()
    }
}

impl TinyVgInner {
    pub fn set_resource_id(&mut self, resource_id: ResourceId) {
        self.is_tiny_vg_dirty = true;
        self.resource_id = resource_id.clone();

        PENDING_RESOURCES.with_borrow_mut(|pending_resources| {
            pending_resources.push_back((resource_id.clone(), ResourceType::TinyVg));
        });

        GUMMY_TREE.with_borrow_mut(|gummy_tree| {
            let context = LayoutContext::TinyVg(TinyVgContext::new(resource_id));
            let node = self
                .element_data
                .layout
                .gummy_node_id
                .expect("Failed to get TinyVg node");
            gummy_tree.set_node_context(node, Some(context));
        });
        self.request_window_redraw();
    }

    pub fn get_resource_id(&self) -> &ResourceId {
        &self.resource_id
    }

    pub(crate) fn draw_tiny_vg(
        render_list: &mut RenderList,
        rectangle: Rectangle,
        resource_manager: &Arc<ResourceManager>,
        resource_id: ResourceId,
        override_color: &Option<Color>,
    ) {
        let resource = resource_manager.get(&resource_id);
        if resource.is_none() {
            return;
        }
        let resource = &resource.unwrap();
        if resource.resource_type != ResourceType::TinyVg {
            return;
        }

        let tiny_vg = resource.data.downcast_ref::<TinyVgData>().unwrap();

        let vg_transform = Affine::IDENTITY;
        let width = rectangle.width();
        let height = rectangle.height();
        let mut svg_width = tiny_vg.header.width as f32;
        let mut svg_height = tiny_vg.header.height as f32;

        if tiny_vg.header.width == 0 {
            svg_width = width;
        }
        if tiny_vg.header.height == 0 {
            svg_height = height;
        }

        let vg_transform = vg_transform.with_translation(kurbo::Vec2::new(rectangle.x() as f64, rectangle.y() as f64));
        let vg_transform =
            vg_transform.pre_scale_non_uniform(width as f64 / svg_width as f64, height as f64 / svg_height as f64);

        let old_transform = render_list.get_transform();
        render_list.set_transform(old_transform * vg_transform);

        for command in &tiny_vg.draw_commands {
            match command {
                DrawCommand::FillPolygon(data) => {
                    let mut path = BezPath::new();
                    if let Some(first) = data.points.first() {
                        path.move_to(to_kurbo_point(*first));
                        for point in data.points.iter().skip(1) {
                            path.line_to(to_kurbo_point(*point));
                        }
                        path.close_path();
                    }
                    let brush = get_brush(&data.style, &tiny_vg.color_table, override_color);
                    fill_path(render_list, path, brush);
                }
                DrawCommand::FillRectangles(data) => {
                    let brush = get_brush(&data.style, &tiny_vg.color_table, override_color);
                    for rectangle in &data.rectangles {
                        render_list.draw_rect(to_rectangle(rectangle), brush.clone());
                    }
                }
                DrawCommand::FillPath(data) => {
                    draw_path(
                        render_list,
                        &data.path,
                        &data.style,
                        None,
                        &tiny_vg.color_table,
                        override_color,
                    );
                }
                DrawCommand::DrawLines(data) => {
                    let brush = get_brush(&data.line_style, &tiny_vg.color_table, override_color);
                    let mut path = BezPath::new();

                    for line in &data.lines {
                        path.move_to(to_kurbo_point(line.start));
                        path.line_to(to_kurbo_point(line.end));
                    }

                    stroke_path(render_list, &path, data.line_width.0, brush);
                }
                DrawCommand::DrawLineLoop(data) => {
                    let brush = get_brush(&data.line_style, &tiny_vg.color_table, override_color);
                    let mut path = BezPath::new();

                    if let Some(first) = data.points.first() {
                        path.move_to(to_kurbo_point(*first));
                        for point in data.points.iter().skip(1) {
                            path.line_to(to_kurbo_point(*point));
                        }
                        path.close_path();
                    }

                    stroke_path(render_list, &path, data.line_width.0, brush);
                }
                DrawCommand::DrawLineStrip(data) => {
                    let brush = get_brush(&data.style, &tiny_vg.color_table, override_color);
                    let mut path = BezPath::new();

                    if let Some(first) = data.points.first() {
                        path.move_to(to_kurbo_point(*first));
                        for point in data.points.iter().skip(1) {
                            path.line_to(to_kurbo_point(*point));
                        }
                    }

                    stroke_path(render_list, &path, data.line_width.0, brush);
                }
                DrawCommand::DrawLinePath(data) => {
                    draw_path(
                        render_list,
                        &data.path,
                        &data.style,
                        Some(&data.line_width),
                        &tiny_vg.color_table,
                        override_color,
                    );
                }
                DrawCommand::OutlineFillPolygon(data) => {
                    let mut path = BezPath::new();
                    if let Some(first) = data.points.first() {
                        path.move_to(to_kurbo_point(*first));
                        for point in data.points.iter().skip(1) {
                            path.line_to(to_kurbo_point(*point));
                        }
                        path.close_path();
                    }

                    let fill_brush = get_brush(&data.fill_style, &tiny_vg.color_table, override_color);
                    fill_path(render_list, path.clone(), fill_brush);

                    let line_brush = get_brush(&data.line_style, &tiny_vg.color_table, override_color);
                    stroke_path(render_list, &path, data.line_width.0, line_brush);
                }
                DrawCommand::OutlineFillRectangles(data) => {
                    let fill_brush = get_brush(&data.fill_style, &tiny_vg.color_table, override_color);
                    let line_brush = get_brush(&data.line_style, &tiny_vg.color_table, override_color);

                    for rectangle in &data.rectangles {
                        let rect = to_rectangle(rectangle);
                        render_list.draw_rect(rect, fill_brush.clone());
                        render_list.draw_rect_outline(rect, line_brush.clone(), data.line_width.0);
                    }
                }
                DrawCommand::OutlineFillPath(data) => {
                    draw_path(
                        render_list,
                        &data.path,
                        &data.fill_style,
                        None,
                        &tiny_vg.color_table,
                        override_color,
                    );
                    draw_path(
                        render_list,
                        &data.path,
                        &data.line_style,
                        Some(&data.line_width),
                        &tiny_vg.color_table,
                        override_color,
                    );
                }
                DrawCommand::TextHint(_data) => {}
            }
        }

        render_list.set_transform(old_transform);
    }
}

fn to_kurbo_point(point: TinyVgPoint) -> Point {
    Point::new(point.x.0, point.y.0)
}

fn to_rectangle(rectangle: &TinyVgRectangle) -> Rectangle {
    Rectangle::from_kurbo(kurbo::Rect::from_origin_size(
        (rectangle.x.0, rectangle.y.0),
        (rectangle.width.0, rectangle.height.0),
    ))
}

fn to_peniko_color(color: RgbaF32) -> Color {
    Color::from(AlphaColor::new([color.0, color.1, color.2, color.3]))
}

fn fill_path(render_list: &mut RenderList, path: BezPath, brush: Brush) {
    render_list.fill_bez_path(path, brush);
}

fn stroke_path(render_list: &mut RenderList, path: &BezPath, line_width: f64, brush: Brush) {
    let outline = kurbo::stroke(path, &Stroke::new(line_width), &StrokeOpts::default(), TOLERANCE);
    render_list.fill_bez_path(outline, brush);
}

fn draw_path(
    render_list: &mut RenderList,
    path: &Path,
    fill_style: &Style,
    line_width: Option<&Unit>,
    color_table: &ColorTable,
    override_color: &Option<Color>,
) {
    let bezier_path = assemble_path(path);
    let brush = get_brush(fill_style, color_table, override_color);

    if let Some(line_width) = line_width {
        stroke_path(render_list, &bezier_path, line_width.0, brush);
    } else {
        fill_path(render_list, bezier_path, brush);
    }
}

fn assemble_path(path: &Path) -> BezPath {
    let mut bezier_path = BezPath::new();

    for segment in &path.segments {
        let mut current = segment.start;
        bezier_path.move_to(to_kurbo_point(current));

        for path_command in &segment.path_commands {
            match path_command {
                PathCommand::Line(point, _line_width) => {
                    bezier_path.line_to(to_kurbo_point(*point));
                    current = current.move_to(point);
                }
                PathCommand::HorizontalLine(horizontal, _line_width) => {
                    let horizontal_end_point = TinyVgPoint {
                        x: *horizontal,
                        y: current.y,
                    };
                    bezier_path.line_to(to_kurbo_point(horizontal_end_point));
                    current = current.move_to(&horizontal_end_point);
                }
                PathCommand::VerticalLine(vertical, _line_width) => {
                    let vertical_end_point = TinyVgPoint {
                        x: current.x,
                        y: *vertical,
                    };
                    bezier_path.line_to(to_kurbo_point(vertical_end_point));
                    current = current.move_to(&vertical_end_point);
                }
                PathCommand::CubicBezier(cubic_bezier, _line_width) => {
                    let end = cubic_bezier.point_1;
                    bezier_path.curve_to(
                        (cubic_bezier.control_point_0.x.0, cubic_bezier.control_point_0.y.0),
                        (cubic_bezier.control_point_1.x.0, cubic_bezier.control_point_1.y.0),
                        (end.x.0, end.y.0),
                    );
                    current = current.move_to(&end);
                }
                PathCommand::ArcCircle(arc_circle, _line_width) => {
                    let arc_start = to_kurbo_point(current);
                    let arc_end = to_kurbo_point(arc_circle.target);

                    let arc = kurbo::SvgArc {
                        from: arc_start,
                        to: arc_end,
                        radii: kurbo::Vec2::new(arc_circle.radius.0, arc_circle.radius.0),
                        x_rotation: 0.0,
                        large_arc: arc_circle.large_arc,
                        sweep: arc_circle.sweep,
                    };

                    if let Some(arc) = kurbo::Arc::from_svg_arc(&arc) {
                        bezier_path.extend(arc.append_iter(TOLERANCE));
                    }

                    current = current.move_to(&arc_circle.target);
                }
                PathCommand::ArcEllipse(arc_ellipse, _line_width) => {
                    let arc_start = to_kurbo_point(current);
                    let arc_end = to_kurbo_point(arc_ellipse.target);

                    let arc = kurbo::SvgArc {
                        from: arc_start,
                        to: arc_end,
                        radii: kurbo::Vec2::new(arc_ellipse.radius_x.0, arc_ellipse.radius_y.0),
                        x_rotation: 0.0,
                        large_arc: arc_ellipse.large_arc,
                        sweep: arc_ellipse.sweep,
                    };

                    if let Some(arc) = kurbo::Arc::from_svg_arc(&arc) {
                        bezier_path.extend(arc.append_iter(TOLERANCE));
                    }

                    current = current.move_to(&arc_ellipse.target);
                }
                PathCommand::ClosePath => {
                    bezier_path.close_path();
                }
                PathCommand::QuadraticBezier(quadratic_bezier, _line_width) => {
                    let end = quadratic_bezier.point_1;
                    bezier_path.quad_to(
                        (
                            to_kurbo_point(quadratic_bezier.control_point).x,
                            to_kurbo_point(quadratic_bezier.control_point).y,
                        ),
                        (to_kurbo_point(end).x, to_kurbo_point(end).y),
                    );

                    current = current.move_to(&end);
                }
            }
        }
    }

    bezier_path
}

fn get_brush(fill_style: &Style, color_table: &ColorTable, override_color: &Option<Color>) -> Brush {
    if let Some(override_color) = override_color {
        return Brush::Color(*override_color);
    }

    match fill_style {
        Style::FlatColor(flat_colored) => {
            let color = color_table[flat_colored.color_index as usize];
            Brush::Color(to_peniko_color(color))
        }
        Style::LinearGradient(linear_gradient) => {
            let color_0 = color_table[linear_gradient.color_index_0 as usize];
            let color_1 = color_table[linear_gradient.color_index_1 as usize];

            let start = to_kurbo_point(linear_gradient.point_0);
            let end = to_kurbo_point(linear_gradient.point_1);

            let linear = Gradient::new_linear(start, end).color_stops(&[
                ColorStop::new(0.0, to_peniko_color(color_0)),
                ColorStop::new(1.0, to_peniko_color(color_1)),
            ]);

            Brush::Gradient(linear)
        }
        Style::RadialGradient(radial_gradient) => {
            let color_0 = color_table[radial_gradient.color_index_0 as usize];
            let color_1 = color_table[radial_gradient.color_index_1 as usize];

            let center = to_kurbo_point(radial_gradient.point_0);
            let edge = to_kurbo_point(radial_gradient.point_1);
            let radius = center.distance(edge);

            let radial = Gradient::new_radial(center, 0.0, center, radius as f32).color_stops(&[
                ColorStop::new(0.0, to_peniko_color(color_0)),
                ColorStop::new(1.0, to_peniko_color(color_1)),
            ]);
            Brush::Gradient(radial)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_tint_restores_the_icons_own_colors() {
        let icon = TinyVg::dummy();
        assert_eq!(icon.inner.borrow().tint, None);
        icon.set_color(Color::BLACK);
        assert_eq!(icon.inner.borrow().tint, Some(Color::BLACK));
        icon.set_color(Color::TRANSPARENT);
        assert_eq!(icon.inner.borrow().tint, None);
    }
}
