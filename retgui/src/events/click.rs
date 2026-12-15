#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use retgui_primitives::geometry::Point;

use crate::platform::{double_click_interval, double_click_tolerance};

use super::{PointerButton, PointerButtonEvent, PointerId, PointerKind};

pub(super) struct ClickState {
    target_id: u64,
    pub(super) pointer_id: PointerId,
    pub(super) button: Option<PointerButton>,
    time: Instant,
    position: Point,
    pub(super) count: u32,
}

impl ClickState {
    pub(super) fn press(previous: Option<&Self>, target_id: u64, event: &PointerButtonEvent) -> Self {
        let time = Instant::now();
        let count = match previous {
            Some(last) if last.continues(target_id, event, time) => last.count.saturating_add(1),
            _ => 1,
        };
        Self {
            target_id,
            pointer_id: event.pointer_id,
            button: event.button,
            time,
            position: event.position,
            count,
        }
    }

    fn continues(&self, target_id: u64, event: &PointerButtonEvent, time: Instant) -> bool {
        if self.target_id != target_id || self.button != event.button {
            return false;
        }

        // On the web winit derives both IDs from the browser's per-contact
        // pointerId. Only the ongoing press needs that ID to match exactly.
        let pointer = event.pointer_id;
        let same_pointer = match (self.pointer_id.pointer_kind, pointer.pointer_kind) {
            (PointerKind::Touch(_), PointerKind::Touch(_)) => {
                self.pointer_id.primary && pointer.primary
                    && (cfg!(target_arch = "wasm32") || self.pointer_id.device_id == pointer.device_id)
            }
            _ => self.pointer_id == pointer,
        };
        if !same_pointer {
            return false;
        }

        let (dx, dy) = double_click_tolerance(event.state.scale_factor);
        (event.position.x - self.position.x).abs() <= dx
            && (event.position.y - self.position.y).abs() <= dy
            && time.duration_since(self.time) <= double_click_interval()
    }
}
