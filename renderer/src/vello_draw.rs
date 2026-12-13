use peniko::kurbo::{Affine, Rect};
use peniko::{BlendMode, Color, Compose, Fill, Mix, Style};
use retgui_primitives::geometry::{Rectangle, Shape, TOLERANCE};
use retgui_primitives::{DrawShape, ImageSource, PaintBrush};
use vello_common::draw;
use vello_common::filter_effects::{Filter, FilterFunction};
use vello_common::paint::{BrushRef, Image, PaintRef};

use crate::{BoxShadowDraw, PaintHandle, RenderCommand, RenderList, SceneData, TextDraw};

use crate::helpers::to_vello_gradient;
use crate::image_cache::ResolvedImage;

pub(crate) trait VelloScene {
    type Resources;

    fn size(&self) -> (u16, u16);
    fn fill(&mut self, draw: draw::FillDraw<'_>);
    fn stroke(&mut self, draw: draw::StrokeDraw<'_>);
    fn push_layer(&mut self, layer: draw::Layer<'_>, transform: Affine);
    fn pop_layer(&mut self);
    fn text(&mut self, draw: &TextDraw, resources: &mut Self::Resources, window: &Rectangle);

    fn replay(
        &mut self,
        list: &RenderList,
        resources: &mut Self::Resources,
        clear_color: Option<Color>,
        window: &Rectangle,
        mut resolve_image: impl FnMut(&ImageSource) -> Option<ResolvedImage>,
    ) {
        if let Some(color) = clear_color {
            let (width, height) = self.size();
            let viewport = Rect::new(0.0, 0.0, width.into(), height.into());
            self.fill(draw::FillDraw::new(viewport, color));
        }

        let data = list.scene_data();
        for &command in list.commands() {
            match command {
                RenderCommand::Rect { rect, paint } => {
                    with_vello_paint(data, paint, &mut resolve_image, |paint| {
                        self.fill(draw::FillDraw::new(rect, paint));
                    });
                }
                RenderCommand::Path { path, paint } => {
                    let path = &data.paths[path];
                    with_vello_paint(data, paint, &mut resolve_image, |paint| {
                        with_vello_shape(&path.shape, |shape| match &path.style {
                            Style::Fill(fill_rule) => self.fill(draw::FillDraw {
                                shape,
                                paint,
                                transform: path.transform,
                                fill_rule: *fill_rule,
                                aliasing_threshold: path.aliasing_threshold,
                                mask: None,
                            }),
                            Style::Stroke(stroke) => self.stroke(draw::StrokeDraw {
                                shape,
                                stroke,
                                paint,
                                transform: path.transform,
                                aliasing_threshold: path.aliasing_threshold,
                                mask: None,
                            }),
                        });
                    });
                }
                RenderCommand::Text(index) => self.text(&data.text[index], resources, window),
                RenderCommand::BoxShadow(index) => self.box_shadow(&data.shadows[index]),
                RenderCommand::PushLayer(index) => {
                    let (shape, transform) = &data.clips[index];
                    with_vello_shape(shape, |clip| {
                        self.push_layer(draw::Layer::default().with_clip(clip), *transform)
                    });
                }
                RenderCommand::PopLayer => self.pop_layer(),
            }
        }
    }

    fn box_shadow(&mut self, shadow: &BoxShadowDraw) {
        let filter = Filter::from_function(FilterFunction::Blur {
            radius: shadow.blur_radius as f32,
        });
        let layer = draw::Layer::default().with_filter(filter);
        let transform = shadow.transform;
        if shadow.inset {
            let padding = (shadow.blur_radius * 1.5) as f32;
            let mut clip_path = shadow.border_box.expand(padding).to_kurbo().to_path(TOLERANCE);
            clip_path.extend(&shadow.path);
            self.push_layer(layer.with_clip(&shadow.outline), transform);
            self.fill(
                draw::FillDraw::new(&clip_path, shadow.color)
                    .with_transform(transform)
                    .with_fill_rule(Fill::EvenOdd),
            );
        } else {
            self.push_layer(layer, transform);
            self.fill(draw::FillDraw::new(&shadow.path, shadow.color).with_transform(transform));
            let cutout = PaintRef::from(Color::WHITE).with_blend_mode(BlendMode::new(Mix::Normal, Compose::DestOut));
            self.fill(draw::FillDraw::new(&shadow.outline, cutout).with_transform(transform));
        }
        self.pop_layer();
    }
}

#[inline(always)]
fn with_vello_shape(shape: &DrawShape, draw: impl FnOnce(draw::DrawShape<'_>)) {
    match shape {
        DrawShape::Rect(rect) => draw(rect.into()),
        DrawShape::Path(path) => draw(path.into()),
        DrawShape::Circle(circle) => draw((&circle.to_kurbo().to_path(TOLERANCE)).into()),
    }
}

#[inline(always)]
fn with_vello_paint(
    data: &SceneData,
    handle: PaintHandle,
    resolve_image: impl FnOnce(&ImageSource) -> Option<ResolvedImage>,
    draw: impl FnOnce(PaintRef<'_>),
) {
    let index = match handle {
        PaintHandle::Solid(color) => return draw(color.into()),
        PaintHandle::Indexed(index) => index,
    };
    let recorded = &data.paints[index];
    let paint = &recorded.paint;
    let bounds = recorded.bounds;
    let mut transform = paint.transform;
    let gradient;
    let image;
    let brush = match &paint.brush {
        PaintBrush::Solid(color) => BrushRef::Solid(*color),
        PaintBrush::Gradient(g) => {
            gradient = to_vello_gradient(Rectangle::from_kurbo(bounds), g);
            BrushRef::Gradient(&gradient)
        }
        PaintBrush::Image(brush) => {
            if !bounds.is_finite() || bounds.width() <= 0.0 || bounds.height() <= 0.0 {
                return;
            }
            let Some(resolved) = resolve_image(&brush.image) else {
                return;
            };
            let fit = Affine::translate((bounds.x0, bounds.y0)).pre_scale_non_uniform(
                bounds.width() / f64::from(resolved.width),
                bounds.height() / f64::from(resolved.height),
            );
            transform *= fit;
            image = Image {
                image: resolved.source,
                sampler: brush.sampler,
            };
            BrushRef::Image((&image).into())
        }
    };
    if recorded.rect_transform != Affine::IDENTITY {
        transform = recorded.rect_transform * transform;
    }
    let paint = PaintRef {
        brush,
        transform,
        blend_mode: paint.blend_mode,
    };
    draw(paint);
}
