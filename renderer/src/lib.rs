#![recursion_limit = "256"]

#[allow(clippy::module_inception)]
pub mod renderer;

#[cfg(feature = "vello_cpu_renderer")]
pub mod vello_cpu;

pub mod blank_renderer;
#[cfg(any(feature = "vello_cpu_renderer", feature = "vello_gpu_renderer"))]
pub(crate) mod helpers;
#[cfg(any(feature = "vello_cpu_renderer", feature = "vello_gpu_renderer"))]
mod image_cache;
#[cfg(feature = "vello_gpu_renderer")]
mod redraw;
pub mod render_command;
mod render_list;
mod renderer_type;
mod screenshot;
mod target_item;
#[cfg(feature = "vello_gpu_renderer")]
pub mod vello_gpu;

#[cfg(any(feature = "vello_cpu_renderer", feature = "vello_gpu_renderer"))]
mod vello_draw;

pub use render_command::{PaintHandle, RecordedPaint, RecordedPath, RenderCommand, SceneData};
pub use retgui_primitives::{
    BoxShadowDraw, Brush, Cap, DrawShape, Fill, FillDraw, Join, Paint, Stroke, StrokeDraw, TextDraw, draw, paint,
    text as text_renderer_data,
};

pub use render_list::{RenderLayer, RenderList};

pub use renderer_type::RendererType;

pub use screenshot::Screenshot;

pub use target_item::{HitTestTargets, TargetItem};
