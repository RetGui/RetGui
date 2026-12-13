use peniko::kurbo::Rect;
use peniko::{BlendMode, Style};

use retgui_primitives::geometry::{Affine, Rectangle};
use retgui_primitives::{BoxShadowDraw, Color, DrawShape, FillDraw, Paint, PaintBrush, StrokeDraw, TextDraw};

use crate::{HitTestTargets, PaintHandle, RecordedPaint, RecordedPath, RenderCommand, SceneData, TargetItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RenderLayer {
    Normal,
    Overlay,
    Popup,
}

impl RenderLayer {
    pub const COUNT: usize = Self::Popup as usize + 1;
}

pub struct RenderList {
    active_layer: RenderLayer,
    commands: [Vec<RenderCommand>; RenderLayer::COUNT],
    data: SceneData,
    pub(crate) needs_backdrop: bool,
    pub targets: HitTestTargets,
    pub cull: Option<Rectangle>,
    pub transform: Affine,
    /// Effective world-space clip while the render list is being built.
    pub(crate) current_clip: Option<Rectangle>,
    pub(crate) clip_stack: Vec<Option<Rectangle>>,
    overlay_stack: Vec<(RenderLayer, Option<Rectangle>)>,
}

impl Default for RenderList {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderList {
    pub fn new() -> Self {
        Self {
            active_layer: RenderLayer::Normal,
            targets: HitTestTargets::default(),
            commands: Default::default(),
            data: SceneData::default(),
            needs_backdrop: false,
            cull: None,
            transform: Affine::IDENTITY,
            current_clip: None,
            clip_stack: Vec::new(),
            overlay_stack: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.targets.clear();
        for commands in &mut self.commands {
            commands.clear();
        }
        self.data.clear();
        self.needs_backdrop = false;
        self.active_layer = RenderLayer::Normal;
        self.transform = Affine::IDENTITY;
        self.clip_stack.clear();
        self.overlay_stack.clear();
        self.current_clip = self.cull;
    }

    #[inline(always)]
    pub fn set_transform(&mut self, transform: Affine) {
        self.transform = transform;
    }

    #[inline(always)]
    pub fn get_transform(&self) -> Affine {
        self.transform
    }

    /// Returns the effective world-space clip while building the render list.
    #[inline(always)]
    pub fn get_clip(&self) -> Option<Rectangle> {
        self.current_clip
    }

    /// Tests a physical rectangle in the current local coordinate system against the window.
    #[inline(always)]
    pub fn culls_rect(&self, rect: Rectangle) -> bool {
        self.culls_bounds(self.transform, || rect.to_kurbo())
    }

    #[inline]
    fn culls_bounds(&self, transform: Affine, bounds: impl FnOnce() -> Rect) -> bool {
        let Some(window) = self.cull else { return false };
        !Self::world_bounds(transform, bounds()).overlaps(window.to_kurbo())
    }

    #[inline(always)]
    fn world_bounds(transform: Affine, rect: Rect) -> Rect {
        if let [sx, 0.0, 0.0, sy, tx, ty] = transform.as_coeffs() {
            Rect::new(
                sx * rect.x0 + tx,
                sy * rect.y0 + ty,
                sx * rect.x1 + tx,
                sy * rect.y1 + ty,
            )
            .abs()
        } else {
            transform.transform_rect_bbox(rect)
        }
    }

    #[inline]
    fn draw_transform(&self, local: Affine) -> Affine {
        if local == Affine::IDENTITY {
            self.transform
        } else {
            self.transform * local
        }
    }

    #[inline(always)]
    pub fn fill(&mut self, draw: FillDraw) {
        let transform = self.draw_transform(draw.transform);
        if let DrawShape::Rect(rect) = draw.shape
            && draw.aliasing_threshold.is_none()
            && let [_, 0.0, 0.0, _, _, _] = transform.as_coeffs()
        {
            let bounds = Self::world_bounds(transform, rect);
            if self.cull.is_some_and(|window| !bounds.overlaps(window.to_kurbo())) {
                return;
            }
            let paint = match Self::solid_color(&draw.paint) {
                Some(color) => PaintHandle::Solid(color),
                None => self.index_paint(draw.paint, transform, rect.abs()),
            };
            self.record(RenderCommand::Rect {
                rect: bounds,
                paint,
            });
            return;
        }
        if self.culls_bounds(transform, || draw.shape.bounds()) {
            return;
        }
        self.record_path(
            draw.shape,
            Style::Fill(draw.fill_rule),
            transform,
            draw.aliasing_threshold,
            draw.paint,
        );
    }

    #[inline]
    pub fn stroke(&mut self, draw: StrokeDraw) {
        let transform = self.draw_transform(draw.transform);
        if self.culls_bounds(transform, || draw.cull_bounds()) {
            return;
        }
        self.record_path(
            draw.shape,
            Style::Stroke(draw.stroke),
            transform,
            draw.aliasing_threshold,
            draw.paint,
        );
    }

    #[inline]
    fn solid_color(paint: &Paint) -> Option<Color> {
        match paint.brush {
            PaintBrush::Solid(color) if paint.blend_mode == BlendMode::default() => Some(color),
            _ => None,
        }
    }

    #[inline]
    fn index_paint(&mut self, paint: Paint, rect_transform: Affine, bounds: Rect) -> PaintHandle {
        self.needs_backdrop |= paint.blend_mode != BlendMode::default();
        let index = self.data.paints.len();
        self.data.paints.push(RecordedPaint {
            paint,
            bounds,
            rect_transform,
        });
        PaintHandle::Indexed(index)
    }

    fn record_path(
        &mut self,
        shape: DrawShape,
        style: Style,
        transform: Affine,
        aliasing_threshold: Option<u8>,
        paint: Paint,
    ) {
        let paint = match Self::solid_color(&paint) {
            Some(color) => PaintHandle::Solid(color),
            None => {
                let bounds = match &style {
                    Style::Fill(_) => shape.bounds(),
                    Style::Stroke(stroke) => shape.bounds().inset(stroke.width.abs() * 0.5),
                };
                self.index_paint(paint, Affine::IDENTITY, bounds)
            }
        };
        let path = self.data.paths.len();
        self.data.paths.push(RecordedPath {
            shape,
            style,
            transform,
            aliasing_threshold,
        });
        self.record(RenderCommand::Path { path, paint });
    }

    #[inline(always)]
    pub fn push_hit_testable(&mut self, id: u64, bounding_box: Rectangle) {
        let transform = self.get_transform();
        if self.culls_rect(bounding_box) {
            return;
        }

        let mut bounding_box = Rectangle::from_kurbo(transform.transform_rect_bbox(bounding_box.to_kurbo()));
        if let Some(clip) = self.get_clip() {
            let Some(clipped) = bounding_box.intersection(&clip) else {
                return;
            };
            bounding_box = clipped;
        }

        self.targets.push(self.active_layer, TargetItem::new(id, bounding_box));
    }

    pub fn draw_text(&mut self, mut draw: TextDraw) {
        draw.transform = self.draw_transform(draw.transform);
        if self.culls_bounds(draw.transform, || draw.viewport.to_kurbo()) {
            return;
        }
        let index = self.data.text.len();
        self.data.text.push(draw);
        self.record(RenderCommand::Text(index));
    }

    pub fn push_layer(&mut self, shape: impl Into<DrawShape>) {
        let shape = shape.into();
        let transform = self.transform;
        let bounds = Rectangle::from_kurbo(transform.transform_rect_bbox(shape.bounds()));
        self.clip_stack.push(self.current_clip);
        self.current_clip = Some(match self.current_clip {
            Some(clip) => clip
                .intersection(&bounds)
                .unwrap_or_else(|| Rectangle::new(0.0, 0.0, -1.0, -1.0)),
            None => bounds,
        });
        let index = self.data.clips.len();
        self.data.clips.push((shape, transform));
        self.record(RenderCommand::PushLayer(index));
    }

    #[inline(always)]
    pub fn pop_layer(&mut self) {
        self.current_clip = self.clip_stack.pop().expect("renderer layer stack underflow");
        self.record(RenderCommand::PopLayer);
    }

    pub fn start_overlay(&mut self) {
        self.start_overlay_layer(RenderLayer::Overlay);
    }

    /// Popups are above overlays.
    pub fn start_popup(&mut self) {
        self.start_overlay_layer(RenderLayer::Popup);
    }

    pub fn clip_for_layer(&self, layer: RenderLayer) -> Option<Rectangle> {
        if layer > self.active_layer {
            self.cull
        } else {
            self.current_clip
        }
    }

    fn start_overlay_layer(&mut self, layer: RenderLayer) {
        self.overlay_stack.push((self.active_layer, self.current_clip));
        self.current_clip = self.clip_for_layer(layer);
        self.active_layer = self.active_layer.max(layer);
    }

    pub fn end_overlay(&mut self) {
        (self.active_layer, self.current_clip) = self.overlay_stack.pop().expect("renderer overlay stack underflow");
    }

    pub fn draw_box_shadow(&mut self, mut draw: BoxShadowDraw) {
        draw.transform = self.draw_transform(draw.transform);
        let index = self.data.shadows.len();
        self.data.shadows.push(draw);
        self.record(RenderCommand::BoxShadow(index));
    }

    pub fn set_cull(&mut self, cull: Option<Rectangle>) {
        self.cull = cull;
        if self.clip_stack.is_empty() {
            self.current_clip = cull;
        }
    }

    #[inline(always)]
    fn record(&mut self, command: RenderCommand) {
        self.commands[self.active_layer as usize].push(command);
    }

    pub fn scene_data(&self) -> &SceneData {
        &self.data
    }

    /// Visits normal content, overlays, and popups in paint order.
    pub fn commands(&self) -> impl Iterator<Item = &RenderCommand> {
        self.commands.iter().flatten()
    }
}
