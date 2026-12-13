pub use retgui_primitives::{ResourceId, image};

use std::any::Any;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use retgui_runtime::RetGuiRuntimeHandle;

use crate::decoders::{image_decoder, tinyvg_decoder};
use crate::resource::Resource;
use crate::resource_map::ResourceMap;
use crate::resource_type::ResourceType;

pub mod decoders;
pub mod resource;
pub mod resource_event;
pub mod resource_type;

mod resource_map;

pub type ResourceFuture = Pin<Box<dyn Future<Output = Box<dyn Any + Send + Sync>> + Send + Sync>>;
pub type DecoderFn = fn(Vec<u8>) -> Option<Box<dyn Any + Send + Sync>>;

pub async fn fetch_data_from_resource_id(id: &ResourceId) -> Option<Vec<u8>> {
    match id {
        ResourceId::File(path) => std::fs::read(path).ok(),
        ResourceId::StaticBytes(bytes) => Some(bytes.to_vec()),
        #[cfg(feature = "http_client")]
        ResourceId::Url(url) => {
            let response = reqwest::get(url).await.ok()?;
            if !response.status().is_success() {
                return None;
            }
            Some(response.bytes().await.ok()?.to_vec())
        }
        #[cfg(not(feature = "http_client"))]
        #[allow(unreachable_patterns)]
        _ => None,
    }
}

pub struct ResourceManager {
    resources: ResourceMap<ResourceId, Resource>,
    pub(crate) runtime: RetGuiRuntimeHandle,
    decoders: HashMap<ResourceType, DecoderFn>,
}

impl ResourceManager {
    pub fn new(retgui_runtime_handle: RetGuiRuntimeHandle) -> Self {
        Self {
            resources: ResourceMap::new(),
            runtime: retgui_runtime_handle,
            decoders: HashMap::from([
                (ResourceType::Image, image_decoder as DecoderFn),
                (ResourceType::TinyVg, tinyvg_decoder as DecoderFn),
            ]),
        }
    }

    pub fn async_download_resource(self: &Arc<Self>, resource_id: ResourceId, resource_type: &ResourceType) {
        let resource_manager = Arc::clone(self);
        let resource_type = resource_type.clone();
        self.runtime.spawn(async move {
            resource_manager.load_resource(resource_id, resource_type).await;
        });
    }

    pub async fn load_resource(&self, resource_id: ResourceId, resource_type: ResourceType) -> bool {
        let Some(decode) = self.decoders.get(&resource_type) else {
            return false;
        };
        let Some(bytes) = fetch_data_from_resource_id(&resource_id).await else {
            return false;
        };
        let Some(data) = decode(bytes) else {
            return false;
        };
        let resource = Resource {
            resource_type,
            data,
            expiration_time: None,
        };
        self.insert(resource_id, Arc::new(resource));
        true
    }

    pub fn contains(&self, resource_id: &ResourceId) -> bool {
        self.resources.contains(resource_id)
    }

    pub fn get(&self, resource_id: &ResourceId) -> Option<Arc<Resource>> {
        self.resources.get(resource_id)
    }

    pub fn insert(&self, resource_id: ResourceId, resource: Arc<Resource>) {
        self.resources.insert(resource_id, resource);
    }
}
