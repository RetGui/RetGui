use peniko::InterpolationAlphaSpace;
use peniko::color::ColorSpaceTag;
use peniko::kurbo::{Shape, Stroke};

use retgui_primitives::geometry::{Affine, Point, Rectangle};
use retgui_primitives::gradient::{Extend, Gradient, GradientKind, HueDirection};

use vello_common::draw::{FillDraw, StrokeDraw};
use vello_common::paint::Paint;

use crate::text_renderer_data::{TextRenderItem, TextRenderLine};
use crate::vello_draw::VelloScene;
use crate::{Brush, TextDraw};

fn brush_to_paint(brush: &Brush, bounds: impl FnOnce() -> Rectangle) -> Paint {
    match brush {
        Brush::Color(color) => Paint::new_color(*color),
        Brush::Gradient(gradient) => Paint::new_gradient(to_vello_gradient(bounds(), gradient)),
    }
}

pub(crate) fn to_vello_gradient(rect: Rectangle, gradient: &Gradient) -> peniko::Gradient {
    let kind: peniko::GradientKind = match &gradient.kind {
        GradientKind::Linear(linear) => {
            let start_x = rect.left() as f64 + (linear.start.x * rect.width as f64);
            let start_y = rect.top() as f64 + (linear.start.y * rect.height as f64);

            let end_x = rect.left() as f64 + (linear.end.x * rect.width as f64);
            let end_y = rect.top() as f64 + (linear.end.y * rect.height as f64);

            peniko::GradientKind::Linear(peniko::LinearGradientPosition {
                start: Point::new(start_x, start_y),
                end: Point::new(end_x, end_y),
            })
        }
        GradientKind::Radial(radial) => {
            let start_center_x = rect.left() as f64 + (radial.start_center.x * rect.width as f64);
            let start_center_y = rect.top() as f64 + (radial.start_center.y * rect.height as f64);

            let end_center_x = rect.left() as f64 + (radial.end_center.x * rect.width as f64);
            let end_center_y = rect.top() as f64 + (radial.end_center.y * rect.height as f64);

            let radius_scale = rect.width.max(rect.height);

            peniko::GradientKind::Radial(peniko::RadialGradientPosition {
                start_center: Point::new(start_center_x, start_center_y),
                start_radius: radial.start_radius * radius_scale,
                end_center: Point::new(end_center_x, end_center_y),
                end_radius: radial.end_radius * radius_scale,
            })
        }
        GradientKind::Sweep(sweep) => {
            let center_x = rect.left() as f64 + (sweep.center.x * rect.width as f64);
            let center_y = rect.top() as f64 + (sweep.center.y * rect.height as f64);

            peniko::GradientKind::Sweep(peniko::SweepGradientPosition {
                center: Point::new(center_x, center_y),
                start_angle: sweep.start_angle,
                end_angle: sweep.end_angle,
            })
        }
    };

    let extend: peniko::Extend = match &gradient.extend {
        Extend::Pad => peniko::Extend::Pad,
        Extend::Repeat => peniko::Extend::Repeat,
        Extend::Reflect => peniko::Extend::Reflect,
    };

    let hue_direction: peniko::color::HueDirection = match &gradient.hue_direction {
        HueDirection::Shorter => peniko::color::HueDirection::Shorter,
        HueDirection::Longer => peniko::color::HueDirection::Longer,
        HueDirection::Increasing => peniko::color::HueDirection::Increasing,
        HueDirection::Decreasing => peniko::color::HueDirection::Decreasing,
    };

    let stops = gradient
        .color_stops
        .iter()
        .map(|c| peniko::ColorStop {
            offset: c.offset,
            color: c.color.into(),
        })
        .collect();

    peniko::Gradient {
        kind,
        extend,
        interpolation_cs: ColorSpaceTag::Srgb,
        hue_direction,
        interpolation_alpha_space: InterpolationAlphaSpace::Premultiplied,
        stops: peniko::ColorStops(stops),
    }
}

pub(crate) fn draw_text<S: VelloScene>(
    scene: &mut S,
    cmd: &TextDraw,
    window: &Rectangle,
    mut draw_glyphs: impl FnMut(&mut S, &TextRenderItem, &Paint, Affine),
) {
    let (transform, lines) = text_layout(cmd, window);
    let fill_rect = |scene: &mut S, rect: &Rectangle, brush: &Brush| {
        let paint = brush_to_paint(brush, || *rect);
        scene.fill(FillDraw::new(rect.to_kurbo(), &paint).with_transform(transform));
    };

    let bounds = std::cell::LazyCell::new(|| text_bounds(&cmd.data.lines).unwrap_or_default());
    let text_paint = |brush: &Brush| brush_to_paint(brush, || *bounds);
    for line in lines {
        for (rect, brush) in line.backgrounds.iter().chain(&line.selections) {
            fill_rect(scene, rect, brush);
        }
        for item in &line.items {
            if let Some(underline) = &item.underline {
                let stroke = Stroke::new(underline.width.into());
                let paint = text_paint(&underline.brush);
                scene.stroke(StrokeDraw::new(&underline.line.to_path(0.1), &stroke, &paint).with_transform(transform));
            }
            let brush = cmd.data.override_brush.as_ref().unwrap_or(&item.brush);
            draw_glyphs(scene, item, &text_paint(brush), transform);
        }
    }

    if cmd.show_cursor
        && let Some((cursor, brush)) = &cmd.data.cursor
    {
        fill_rect(scene, cursor, brush);
    }
}

fn text_layout<'a>(draw: &'a TextDraw, window: &Rectangle) -> (Affine, &'a [TextRenderLine]) {
    let origin = draw.origin.unwrap_or_else(|| draw.viewport.position());
    let scroll = f64::from(draw.text_scroll.unwrap_or_default().scroll_y);
    let transform = draw.transform * Affine::translate((origin.x, origin.y - scroll));
    let lines = draw.data.lines.as_slice();

    let [_, yx, _, yy, _, ty] = transform.as_coeffs();
    let (top, bottom) = if yx == 0.0 && yy == 1.0 {
        (f64::from(window.y) - ty, f64::from(window.bottom()) - ty)
    } else {
        let local_window = transform.inverse().transform_rect_bbox(window.to_kurbo());
        if !local_window.is_finite() {
            return (transform, lines);
        }
        (local_window.y0, local_window.y1)
    };
    let first = lines.partition_point(|line| f64::from(line.max_y) < top);
    let lines = &lines[first..];
    let count = lines.partition_point(|line| f64::from(line.min_y) <= bottom);
    (transform, &lines[..count])
}

fn text_bounds(lines: &[TextRenderLine]) -> Option<Rectangle> {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for line in lines {
        if line.items.iter().any(|item| !item.glyphs.is_empty()) {
            min_x = min_x.min(line.min_x);
            max_x = max_x.max(line.max_x);
            min_y = min_y.min(line.min_y);
            max_y = max_y.max(line.max_y);
        }
    }

    if min_x.is_finite() && max_x.is_finite() && min_y.is_finite() && max_y.is_finite() {
        Some(Rectangle::new(min_x, min_y, max_x - min_x, max_y - min_y))
    } else {
        None
    }
}

#[cfg(feature = "vello_cpu_renderer")]
pub const fn rgba_to_encoded_u32(r: u32, g: u32, b: u32, a: u32) -> u32 {
    b | (g << 8) | (r << 16) | (a << 24)
}
