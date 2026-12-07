use std::fmt::Display;
use std::hash::{Hash, Hasher};
use std::mem::discriminant;
use std::path::PathBuf;
use std::{fmt, fs, ptr};

#[cfg(feature = "http_client")]
use crate::ResourceId::Url;
use crate::ResourceId::{File, StaticBytes};

#[derive(Clone, Debug, Eq)]
pub enum ResourceId {
    #[cfg(feature = "http_client")]
    Url(String),
    File(PathBuf),
    StaticBytes(&'static [u8]),
}

impl PartialEq for ResourceId {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            #[cfg(feature = "http_client")]
            (Url(left), Url(right)) => left == right,
            (File(left), File(right)) => left == right,
            (StaticBytes(left), StaticBytes(right)) => ptr::eq(*left, *right),
            _ => false,
        }
    }
}

impl Hash for ResourceId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        discriminant(self).hash(state);
        match self {
            #[cfg(feature = "http_client")]
            Url(url) => url.hash(state),
            File(path) => path.hash(state),
            StaticBytes(bytes) => ptr::hash(*bytes, state),
        }
    }
}

impl Display for ResourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "http_client")]
            Url(url) => write!(f, "URL: {url}"),
            File(file_path) => write!(f, "File: {:?}", file_path.as_os_str().to_str()),
            StaticBytes(bytes) => write!(f, "Static Bytes: {:?}", bytes.as_ptr()),
        }
    }
}

static DUMMY_BYTES: [u8; 0] = [0u8; 0];

impl ResourceId {
    pub const DUMMY: ResourceId = ResourceId::StaticBytes(&DUMMY_BYTES);

    pub async fn fetch_data_from_resource_id(&self) -> Option<Vec<u8>> {
        match self {
            #[cfg(feature = "http_client")]
            Url(url) => {
                let res = reqwest::get(url).await;

                if let Ok(data) = res {
                    if !data.status().is_success() {
                        //tracing::warn!("Failed to fetch the resource from {}, Status: {}", url, data.status());
                        return None;
                    }

                    let bytes = data.bytes().await.ok();

                    bytes.map(|b| b.to_vec())
                } else {
                    None
                }
            }
            File(path) => {
                let file = fs::read(path);
                if let Ok(data) = file {
                    return Some(data);
                }
                //tracing::warn!("Failed to find the local file: {:?}", path.as_os_str().to_str());
                None
            }
            StaticBytes(bytes) => Some(bytes.to_vec()),
        }
    }
}
