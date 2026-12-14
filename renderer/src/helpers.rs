use glifo::{Glyph, GlyphRenderError, GlyphRunBackend, GlyphRunBuilder};

use peniko::color::ColorSpaceTag;
use peniko::kurbo::{Affine, BezPath, Shape, Stroke};
use peniko::{BlendMode, Color, Compose, Fill, InterpolationAlphaSpace, Mix};

use retgui_primitives::NonNegativeF32;
use retgui_primitives::geometry::{Point, Rectangle, TOLERANCE};
use retgui_primitives::gradient::{Extend, GradientKind, HueDirection};

use vello_common::draw::{FillDraw, Layer, StrokeDraw};
use vello_common::filter_effects::{Filter, FilterFunction};
use vello_common::paint::{Paint, PaintRef};

use crate::Brush;
use crate::render_command::{BoxShadowCmd, DrawBoxShadow, DrawRectCmd, DrawTextCmd};
use crate::text_renderer_data::{TextRenderItem, TextRenderLine};

pub(crate) fn brush_to_paint(rect: Rectangle, brush: &Brush) -> Paint {
    match brush {
        Brush::Color(color) => Paint::new_color(*color),
        Brush::Gradient(gradient) => {
            let width = rect.width();
            let height = rect.height();
            let kind: peniko::GradientKind = match &gradient.kind {
                GradientKind::Linear(linear) => {
                    let start_x = rect.left() as f64 + (linear.start.x * width as f64);
                    let start_y = rect.top() as f64 + (linear.start.y * height as f64);

                    let end_x = rect.left() as f64 + (linear.end.x * width as f64);
                    let end_y = rect.top() as f64 + (linear.end.y * height as f64);

                    peniko::GradientKind::Linear(peniko::LinearGradientPosition {
                        start: Point::new(start_x, start_y),
                        end: Point::new(end_x, end_y),
                    })
                }
                GradientKind::Radial(radial) => {
                    let start_center_x = rect.left() as f64 + (radial.start_center.x * width as f64);
                    let start_center_y = rect.top() as f64 + (radial.start_center.y * height as f64);

                    let end_center_x = rect.left() as f64 + (radial.end_center.x * width as f64);
                    let end_center_y = rect.top() as f64 + (radial.end_center.y * height as f64);

                    let radius_scale = width.max(height);

                    peniko::GradientKind::Radial(peniko::RadialGradientPosition {
                        start_center: Point::new(start_center_x, start_center_y),
                        start_radius: radial.start_radius * radius_scale,
                        end_center: Point::new(end_center_x, end_center_y),
                        end_radius: radial.end_radius * radius_scale,
                    })
                }
                GradientKind::Sweep(sweep) => {
                    let center_x = rect.left() as f64 + (sweep.center.x * width as f64);
                    let center_y = rect.top() as f64 + (sweep.center.y * height as f64);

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

            let stops: Vec<peniko::ColorStop> = gradient
                .color_stops
                .iter()
                .map(|c| peniko::ColorStop {
                    offset: c.offset,
                    color: c.color.into(),
                })
                .collect();

            Paint::new_gradient(peniko::Gradient {
                kind,
                extend,
                interpolation_cs: ColorSpaceTag::Srgb,
                hue_direction,
                interpolation_alpha_space: InterpolationAlphaSpace::Premultiplied,
                stops: peniko::ColorStops(stops.into()),
            })
        }
    }
}

fn inset_shadow_path(shadow: &DrawBoxShadow) -> BezPath {
    let padding = (shadow.blur_radius * 1.5) as f32;
    let mut path = shadow.border_box.expand(padding).to_kurbo().to_path(TOLERANCE);
    let offset = Affine::translate(shadow.offset);
    path.extend(shadow.path.iter().map(|el| offset * el));
    path
}

pub(crate) fn draw_box_shadow<S>(
    scene: &mut S,
    cmd: &BoxShadowCmd,
    push_layer: impl Fn(&mut S, Layer<'_>, Affine),
    fill: impl Fn(&mut S, FillDraw<'_>),
    pop_layer: impl Fn(&mut S),
) {
    let filter = Filter::from_function(FilterFunction::Blur {
        radius: (cmd.box_shadow.blur_radius * 0.5) as f32,
    });
    let layer = Layer::default().with_filter(filter);

    if cmd.box_shadow.inset {
        let clip_path = inset_shadow_path(&cmd.box_shadow);
        push_layer(scene, layer.with_clip(&cmd.box_shadow.outline), cmd.transform);
        fill(
            scene,
            FillDraw::new(&clip_path, cmd.box_shadow.color)
                .with_transform(cmd.transform)
                .with_fill_rule(Fill::EvenOdd),
        );
    } else {
        // Blur the whole shadow before cutting out the box, even when the background is transparent.
        push_layer(scene, Layer::default(), cmd.transform);
        if cmd.box_shadow.blur_radius > 0.0 {
            push_layer(scene, layer, cmd.transform);
        }
        let transform = cmd.transform * Affine::translate(cmd.box_shadow.offset);
        fill(
            scene,
            FillDraw::new(&cmd.box_shadow.path, cmd.box_shadow.color).with_transform(transform),
        );
        if cmd.box_shadow.blur_radius > 0.0 {
            pop_layer(scene);
        }

        let cutout = PaintRef::from(Color::WHITE).with_blend_mode(BlendMode::new(Mix::Normal, Compose::DestOut));
        fill(
            scene,
            FillDraw::new(&cmd.box_shadow.outline, cutout).with_transform(cmd.transform),
        );
    }
    pop_layer(scene);
}

pub(crate) fn draw_text<S>(
    scene: &mut S,
    cmd: &DrawTextCmd,
    window: &Rectangle,
    draw_rect: impl Fn(&mut S, &DrawRectCmd),
    draw_stroke: impl Fn(&mut S, StrokeDraw<'_>),
    mut draw_glyphs: impl FnMut(&mut S, &TextRenderItem, &Paint, Affine),
) {
    let text_container = Rectangle::from_kurbo(cmd.transform.transform_rect_bbox(cmd.rect.to_kurbo()));
    let scroll = cmd.text_scroll.unwrap_or_default().scroll_y;
    let transform = cmd.transform * Affine::translate((cmd.rect.x() as f64, cmd.rect.y() as f64 - scroll as f64));

    let text_render = &cmd.data;
    let text_paint_bounds = text_bounds(&text_render.lines).unwrap_or_default();

    let draw_text_rect = |scene: &mut S, rect: &Rectangle, brush: &Brush| {
        draw_rect(
            scene,
            &DrawRectCmd {
                rect: position_text_rect(*rect, cmd.rect, scroll),
                brush: brush.clone(),
                transform: cmd.transform,
            },
        );
    };

    for line in &text_render.lines {
        let scrolled_text_container_y = text_container.y() - scroll;
        let line_top = scrolled_text_container_y + line.min_y;
        let line_bottom = scrolled_text_container_y + line.max_y;

        if line_bottom < window.top() {
            continue;
        }
        if line_top > window.bottom() {
            break;
        }

        // Draw background and selection
        for (rect, brush) in line.backgrounds.iter().chain(&line.selections) {
            draw_text_rect(scene, rect, brush);
        }

        // Draw the text
        for item in &line.items {
            if let Some(underline) = &item.underline {
                let stroke = Stroke::new(underline.width.into());
                let paint = brush_to_paint(text_paint_bounds, &underline.brush);
                draw_stroke(
                    scene,
                    StrokeDraw::new(&underline.line.to_path(0.1), &stroke, &paint).with_transform(transform),
                );
            }

            let brush = text_render.override_brush.as_ref().unwrap_or(&item.brush);
            let paint = brush_to_paint(text_paint_bounds, brush);
            draw_glyphs(scene, item, &paint, transform);
        }
    }

    // Draw the cursor
    if cmd.show_cursor
        && let Some((cursor, cursor_brush)) = &text_render.cursor
    {
        draw_text_rect(scene, cursor, cursor_brush);
    }
}

pub(crate) fn fill_glyphs<'a>(
    run: GlyphRunBuilder<'a, impl GlyphRunBackend<'a>>,
    item: &'a TextRenderItem,
    use_glyph_cache: bool,
) -> Result<(), GlyphRenderError> {
    run.atlas_cache(use_glyph_cache)
        .font_size(item.font_size)
        .normalized_coords(&item.normalized_coords)
        .fill_glyphs(item.glyphs.iter().map(|glyph| Glyph {
            id: glyph.id,
            x: glyph.x,
            y: glyph.y,
        }))
}

fn position_text_rect(mut rect: Rectangle, container: Rectangle, scroll: f32) -> Rectangle {
    rect.set_x(rect.x() + container.x());
    rect.set_y(rect.y() - scroll + container.y());
    rect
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
        let width = NonNegativeF32::new(max_x - min_x)?;
        let height = NonNegativeF32::new(max_y - min_y)?;
        Some(Rectangle::new(min_x, min_y, width, height))
    } else {
        None
    }
}

#[cfg(feature = "vello_cpu_renderer")]
pub const fn rgba_to_encoded_u32(r: u32, g: u32, b: u32, a: u32) -> u32 {
    b | (g << 8) | (r << 16) | (a << 24)
}
