use retgui_primitives::ImageResource;
use vello_common::TextureId;
use vello_common::paint::{ImageSource, TextureRegion};
use vello_gpu::TextureBindings;
use wgpu::util::DeviceExt;

use crate::image_cache::{rgba_bytes, to_pixmap};
use crate::vello_gpu::render_context::DeviceHandle;

pub(crate) fn upload_image(
    device_handle: &DeviceHandle,
    texture_bindings: &mut TextureBindings,
    id: TextureId,
    image: &ImageResource,
) -> Option<ImageSource> {
    let (width, height) = image.image.dimensions();
    let limit = device_handle.device.limits().max_texture_dimension_2d;
    if width > limit || height > limit {
        return None;
    }

    let pixels = rgba_bytes(image);
    let has_alpha = pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != u8::MAX);
    let pixmap;
    let pixels = if has_alpha {
        pixmap = to_pixmap(image)?;
        pixmap.data_as_u8_slice()
    } else {
        pixels
    };
    let texture = device_handle.device.create_texture_with_data(
        &device_handle.queue,
        &wgpu::TextureDescriptor {
            label: Some("RetGui image"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        pixels,
    );
    texture_bindings.insert(id, texture.create_view(&Default::default()));
    Some(ImageSource::external_texture(id, TextureRegion::Full, has_alpha))
}
