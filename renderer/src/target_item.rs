use retgui_primitives::geometry::Rectangle;

use crate::RenderLayer;

#[derive(Debug)]
pub struct TargetItem {
    pub custom_id: u64,
    pub rectangle: Rectangle,
    pub layer: RenderLayer,
}

impl TargetItem {
    pub fn new(custom_id: u64, rectangle: Rectangle, layer: RenderLayer) -> Self {
        Self {
            custom_id,
            rectangle,
            layer,
        }
    }

    /// Sorts the items by their layer.
    pub fn sort_by_layer(targets: &mut [TargetItem]) {
        targets.sort_by_key(|target| target.layer);
    }
}
