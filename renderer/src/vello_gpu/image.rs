use std::sync::Arc;

use kurbo::Affine;

use retgui_resource_manager::ResourceManager;
use retgui_resource_manager::image::ImageResource;
use retgui_resource_manager::resource::Resource;
use retgui_resource_manager::resource_type::ResourceType;

use vello_common::paint::{ImageSource, PaintType, TextureRegion};
use vello_common::peniko::ImageAlphaType;
use vello_common::pixmap::{PixelMetadata, Pixmap};
use vello_common::{TextureId, kurbo};

use vello_gpu::{Scene, TextureBindings};

use wgpu::util::DeviceExt;

use crate::render_command::DrawImageCmd;
#[cfg(feature = "video")]
use crate::render_command::DrawImageFrameCmd;
use crate::resource_mapper::{RendererResourceId, ResourceMapper};
use crate::vello_gpu::render_context::DeviceHandle;
use retgui_primitives::geometry::Rectangle;

pub(crate) fn upload_image(
    cmd: &DrawImageCmd,
    resource_manager: Arc<ResourceManager>,
    resource_mapper: &mut ResourceMapper,
    texture_bindings: &mut TextureBindings,
    device_handle: &DeviceHandle,
) -> Option<RendererResourceId> {
    let resource = resource_manager.get(&cmd.resource_id)?;
    let image = resource_to_image_resource(resource.as_ref())?;

    // TODO: Handle expired images
    let resource_id = if let Some(resource_id) = resource_mapper.get(&cmd.resource_id) {
        resource_id
    } else {
        let pixmap = to_pixmap(image)?;
        let image_id = resource_mapper
            .resources
            .values()
            .map(|id| id.0)
            .max()
            .unwrap_or(0)
            .checked_add(1)?;
        upload_texture(
            device_handle,
            texture_bindings,
            TextureId(image_id),
            image,
            pixmap.data_as_u8_slice(),
        )?;
        let renderer_resource_id = RendererResourceId(image_id);

        resource_mapper.add_mapping(cmd.resource_id.clone(), renderer_resource_id.clone());

        renderer_resource_id
    };

    Some(resource_id)
}

fn to_pixmap(image: &ImageResource) -> Option<Pixmap> {
    let width = u16::try_from(image.get_width()).ok().filter(|&v| v > 0)?;
    let height = u16::try_from(image.get_height()).ok().filter(|&v| v > 0)?;
    let pixmap = Pixmap::from_parts(
        image.image.as_raw().clone(),
        width,
        height,
        PixelMetadata::new(ImageAlphaType::Alpha, true),
    );
    Some(pixmap)
}

fn upload_texture(
    device_handle: &DeviceHandle,
    texture_bindings: &mut TextureBindings,
    id: TextureId,
    image: &ImageResource,
    pixels: &[u8],
) -> Option<()> {
    let (width, height) = (image.get_width(), image.get_height());
    let limit = device_handle.device.limits().max_texture_dimension_2d;
    if width == 0 || height == 0 || width > limit || height > limit {
        return None;
    }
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
    Some(())
}

#[cfg(feature = "video")]
pub(crate) fn draw_image_frame(
    cmd: &DrawImageFrameCmd,
    scene: &mut Scene,
    id: TextureId,
    bindings: &mut TextureBindings,
    device: &DeviceHandle,
) -> Option<()> {
    let pixels = cmd.image.image.as_raw();
    if pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != u8::MAX) {
        let pixmap = to_pixmap(&cmd.image)?;
        upload_texture(device, bindings, id, &cmd.image, pixmap.data_as_u8_slice())?;
    } else {
        upload_texture(device, bindings, id, &cmd.image, pixels)?;
    }
    paint_image(scene, cmd.rect, cmd.transform, &cmd.image, id);
    Some(())
}

pub(crate) fn draw_image(
    cmd: &DrawImageCmd,
    scene: &mut Scene,
    resource_manager: Arc<ResourceManager>,
    resource_id: RendererResourceId,
) {
    let Some(resource) = resource_manager.get(&cmd.resource_id) else {
        return;
    };
    let Some(image) = resource_to_image_resource(resource.as_ref()) else {
        return;
    };

    paint_image(scene, cmd.rect, cmd.transform, image, TextureId(resource_id.0));
}

fn paint_image(scene: &mut Scene, rect: Rectangle, parent: Affine, image: &ImageResource, id: TextureId) {
    let mut transform = Affine::IDENTITY;
    transform = transform.with_translation(kurbo::Vec2::new(rect.x as f64, rect.y as f64));
    transform = transform.pre_scale_non_uniform(
        rect.width as f64 / image.get_width() as f64,
        rect.height as f64 / image.get_height() as f64,
    );
    scene.set_transform(parent * transform);
    scene.reset_paint_transform();

    let vello_image = vello_common::paint::Image {
        image: ImageSource::external_texture(id, TextureRegion::Full, true),
        sampler: Default::default(),
    };

    scene.set_paint(PaintType::Image(vello_image));
    scene.fill_rect(&kurbo::Rect::new(
        0.0,
        0.0,
        image.get_width() as f64,
        image.get_height() as f64,
    ));
}

fn resource_to_image_resource(resource: &Resource) -> Option<&ImageResource> {
    if resource.resource_type != ResourceType::Image {
        return None;
    }
    resource.data.downcast_ref::<ImageResource>()
}
