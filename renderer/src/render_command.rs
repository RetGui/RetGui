use peniko::Style;
use peniko::kurbo::{Affine, Rect};
use retgui_primitives::{BoxShadowDraw, Color, DrawShape, Paint, TextDraw};

#[derive(Clone, Copy, Debug)]
pub enum PaintHandle {
    Solid(Color),
    Indexed(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum RenderCommand {
    Rect { rect: Rect, paint: PaintHandle },
    Path { path: usize, paint: PaintHandle },
    Text(usize),
    BoxShadow(usize),
    PushLayer(usize),
    PopLayer,
}

pub struct RecordedPath {
    pub shape: DrawShape,
    pub style: Style,
    pub transform: Affine,
    pub aliasing_threshold: Option<u8>,
}

pub struct RecordedPaint {
    pub paint: Paint,
    pub bounds: Rect,
    pub rect_transform: Affine,
}

#[derive(Default)]
pub struct SceneData {
    pub paints: Vec<RecordedPaint>,
    pub paths: Vec<RecordedPath>,
    pub text: Vec<TextDraw>,
    pub shadows: Vec<BoxShadowDraw>,
    pub clips: Vec<(DrawShape, Affine)>,
}

impl SceneData {
    pub(crate) fn clear(&mut self) {
        self.paints.clear();
        self.paths.clear();
        self.text.clear();
        self.shadows.clear();
        self.clips.clear();
    }
}
