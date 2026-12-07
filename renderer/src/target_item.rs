use retgui_primitives::geometry::Rectangle;

use crate::RenderLayer;

#[derive(Debug)]
pub struct TargetItem {
    pub custom_id: u64,
    pub rectangle: Rectangle,
}

impl TargetItem {
    pub fn new(custom_id: u64, rectangle: Rectangle) -> Self {
        Self { custom_id, rectangle }
    }
}

#[derive(Debug, Default)]
pub struct HitTestTargets {
    layers: [Vec<TargetItem>; RenderLayer::COUNT],
}

impl HitTestTargets {
    pub fn push(&mut self, layer: RenderLayer, target: TargetItem) {
        self.layers[layer as usize].push(target);
    }

    /// Visits targets in reverse paint order, newest first within each layer.
    pub fn front_to_back(&self) -> impl Iterator<Item = &TargetItem> {
        self.layers.iter().flatten().rev()
    }

    pub fn clear(&mut self) {
        for layer in &mut self.layers {
            layer.clear();
        }
    }

    pub fn layer_lengths(&self) -> [usize; RenderLayer::COUNT] {
        self.layers.each_ref().map(Vec::len)
    }

    pub fn truncate(&mut self, lengths: [usize; RenderLayer::COUNT]) {
        for (layer, len) in self.layers.iter_mut().zip(lengths) {
            layer.truncate(len);
        }
    }
}