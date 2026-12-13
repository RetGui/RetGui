use std::sync::Arc;

use retgui_primitives::ImageResource;
use vello_common::paint::ImageSource;

use crate::image_cache::to_pixmap;

pub(crate) fn upload_image(_: u64, image: &ImageResource) -> Option<ImageSource> {
    Some(ImageSource::Pixmap(Arc::new(to_pixmap(image)?)))
}
