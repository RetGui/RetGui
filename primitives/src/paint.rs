use std::sync::Arc;

use peniko::kurbo::Affine;
pub use peniko::{BlendMode, Compose, Extend, ImageQuality, ImageSampler, Mix};

use crate::{Gradient, ImageResource, ResourceId};

#[derive(Clone, Debug)]
pub enum ImageSource {
    Resource(ResourceId),
    Frame(Arc<ImageResource>),
}

pub type ImageBrush = peniko::ImageBrush<ImageSource>;

pub type PaintBrush = peniko::Brush<ImageBrush, Gradient>;

#[derive(Clone, Debug)]
pub struct Paint {
    pub brush: PaintBrush,
    pub transform: Affine,
    pub blend_mode: BlendMode,
}

impl Paint {
    pub fn new(brush: impl Into<PaintBrush>) -> Self {
        Self {
            brush: brush.into(),
            transform: Affine::IDENTITY,
            blend_mode: BlendMode::default(),
        }
    }

    #[inline]
    pub fn image(id: ResourceId) -> Self {
        Self::new(ImageBrush {
            image: ImageSource::Resource(id),
            sampler: ImageSampler::default(),
        })
    }

    #[inline]
    pub fn image_frame(frame: Arc<ImageResource>) -> Self {
        Self::new(ImageBrush {
            image: ImageSource::Frame(frame),
            sampler: ImageSampler::default(),
        })
    }

    #[must_use]
    pub fn with_transform(mut self, transform: Affine) -> Self {
        self.transform = transform;
        self
    }

    #[must_use]
    pub fn with_blend_mode(mut self, blend_mode: BlendMode) -> Self {
        self.blend_mode = blend_mode;
        self
    }
}

impl<B: Into<PaintBrush>> From<B> for Paint {
    fn from(brush: B) -> Self {
        Self::new(brush)
    }
}
