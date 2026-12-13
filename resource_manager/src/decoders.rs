use std::any::Any;

use retgui_logging::info;

use tinyvg_rs::TinyVg;

use crate::image::ImageResource;

pub fn image_decoder(bytes: Vec<u8>) -> Option<Box<dyn Any + Send + Sync>> {
    let image = image::load_from_memory(&bytes).ok()?.into_rgba8();
    info!("Image decoded");
    Some(Box::new(ImageResource { image }))
}

pub fn tinyvg_decoder(bytes: Vec<u8>) -> Option<Box<dyn Any + Send + Sync>> {
    Some(Box::new(TinyVg::from_bytes(&bytes).ok()?))
}
