use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak};

use retgui_primitives::{ImageResource, ImageSource, ResourceId};
use retgui_resource_manager::ResourceManager;
use retgui_resource_manager::resource::Resource;
use retgui_resource_manager::resource_type::ResourceType;
use vello_common::paint::ImageSource as VelloImageSource;
use vello_common::peniko::ImageAlphaType;
use vello_common::pixmap::{PixelMetadata, Pixmap};

#[derive(Clone)]
pub(crate) struct ResolvedImage {
    pub source: VelloImageSource,
    pub width: u32,
    pub height: u32,
}

struct CachedImage {
    resource: Weak<Resource>,
    image: ResolvedImage,
    id: u64,
    used: bool,
}

struct CachedFrame {
    _source: Weak<ImageResource>,
    image: Option<ResolvedImage>,
}

#[derive(Default)]
pub(crate) struct ImageCache {
    entries: HashMap<ResourceId, CachedImage>,
    missing: HashSet<ResourceId>,
    frames: HashMap<usize, CachedFrame>,
    next_id: u64,
}

impl ImageCache {
    pub fn resolve(
        &mut self,
        source: &ImageSource,
        resources: &ResourceManager,
        upload: impl FnOnce(u64, &ImageResource) -> Option<VelloImageSource>,
    ) -> Option<ResolvedImage> {
        match source {
            ImageSource::Frame(frame) => {
                let key = Arc::as_ptr(frame).addr();
                if let Some(cached) = self.frames.get(&key) {
                    return cached.image.clone();
                }
                self.next_id = self.next_id.checked_add(1)?;
                let image = Self::upload(frame, self.next_id, upload);
                self.frames.insert(
                    key,
                    CachedFrame {
                        _source: Arc::downgrade(frame),
                        image: image.clone(),
                    },
                );
                image
            }
            ImageSource::Resource(key) => {
                if self.missing.contains(key) {
                    return None;
                }
                let image = self.resolve_resource(key, resources, upload);
                if image.is_none() {
                    self.missing.insert(key.clone());
                }
                image
            }
        }
    }

    fn resolve_resource(
        &mut self,
        key: &ResourceId,
        resources: &ResourceManager,
        upload: impl FnOnce(u64, &ImageResource) -> Option<VelloImageSource>,
    ) -> Option<ResolvedImage> {
        let cached = self.entries.get_mut(key);
        if let Some(entry) = &cached
            && entry.used
        {
            return Some(entry.image.clone());
        }
        let resource = resources.get(key)?;
        if resource.resource_type != ResourceType::Image {
            return None;
        }
        let id = if let Some(entry) = cached {
            if entry.resource.as_ptr() == Arc::as_ptr(&resource) {
                entry.used = true;
                return Some(entry.image.clone());
            }
            entry.id
        } else {
            self.next_id = self.next_id.checked_add(1)?;
            self.next_id
        };
        let image = Self::upload(resource.data.downcast_ref::<ImageResource>()?, id, upload)?;
        self.entries.insert(
            key.clone(),
            CachedImage {
                resource: Arc::downgrade(&resource),
                image: image.clone(),
                id,
                used: true,
            },
        );
        Some(image)
    }

    fn upload(
        image: &ImageResource,
        id: u64,
        upload: impl FnOnce(u64, &ImageResource) -> Option<VelloImageSource>,
    ) -> Option<ResolvedImage> {
        let (width, height) = image.image.dimensions();
        if width == 0 || height == 0 {
            return None;
        }
        Some(ResolvedImage {
            source: upload(id, image)?,
            width,
            height,
        })
    }

    pub fn finish_frame(&mut self, mut release: impl FnMut(u64)) {
        self.missing.clear();
        self.frames.clear();
        self.entries.retain(|_, entry| {
            let keep = std::mem::take(&mut entry.used);
            if !keep {
                release(entry.id);
            }
            keep
        });
    }
}

pub(crate) fn rgba_bytes(image: &ImageResource) -> &[u8] {
    let len = image.image.pixels().len() * 4;
    &image.image.as_raw()[..len]
}

pub(crate) fn to_pixmap(image: &ImageResource) -> Option<Pixmap> {
    let width = u16::try_from(image.get_width()).ok()?;
    let height = u16::try_from(image.get_height()).ok()?;
    Some(Pixmap::from_parts(
        rgba_bytes(image).to_vec(),
        width,
        height,
        PixelMetadata::new(ImageAlphaType::Alpha, true),
    ))
}
