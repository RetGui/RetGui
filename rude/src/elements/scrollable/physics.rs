use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use crate::events::PointerId;

const WHEEL_DRAG: f32 = 24.0;
const TOUCH_DRAG: f32 = 6.0;
const STOP_DISTANCE: f32 = 0.1;
const MIN_FLING_SPEED: f32 = 50.0;
const MAX_FLING_SPEED: f32 = 5000.0;
const TOUCH_SLOP: f32 = 3.0;

#[derive(Debug, Clone, Copy, Default)]
pub(super) enum ScrollPhysics {
    #[default]
    Idle,
    Drag {
        pointer: PointerId,
        last_y: f64,
        touch: Option<TouchVelocity>,
    },
    Glide {
        start: f32,
        target: f32,
        started: Instant,
        wheel: bool,
    },
}

#[derive(Debug, Clone, Copy)]
pub(super) struct TouchVelocity {
    last_move: Instant,
    speed: f32,
    drag_distance: f32,
}

impl ScrollPhysics {
    pub(super) fn wheel(&mut self, position: f32, delta: f32, max: f32) {
        let (start, base) = match *self {
            Self::Glide {
                target,
                wheel: true,
                ..
            } if (target - position) * delta > 0.0 => (self.advance_frame(max).unwrap_or(position), target),
            _ => (position, position),
        };
        let target = (base + delta).clamp(0.0, max);
        *self = if target == position {
            Self::Idle
        } else {
            Self::Glide {
                start,
                target,
                started: Instant::now(),
                wheel: true,
            }
        };
    }

    pub(super) fn begin_drag(&mut self, pointer: PointerId, y: f64, touch: bool) {
        *self = Self::Drag {
            pointer,
            last_y: y,
            touch: touch.then(|| TouchVelocity {
                last_move: Instant::now(),
                speed: 0.0,
                drag_distance: 0.0,
            }),
        };
    }

    pub(super) fn drag_pointer(&self) -> Option<PointerId> {
        match self {
            Self::Drag { pointer, .. } => Some(*pointer),
            _ => None,
        }
    }

    pub(super) fn is_dragging(&self) -> bool {
        match self {
            Self::Drag { touch, .. } => touch.is_none_or(|touch| touch.drag_distance >= TOUCH_SLOP),
            _ => false,
        }
    }

    pub(super) fn drag_to(&mut self, y: f64, thumb_scale: f32) -> f32 {
        let Self::Drag { last_y, touch, .. } = self else {
            return 0.0;
        };
        let delta = (y - *last_y) as f32;
        *last_y = y;
        if let Some(touch) = touch {
            touch.record(-delta, Instant::now());
            -delta
        } else {
            delta * thumb_scale
        }
    }

    pub(super) fn release(&mut self, position: f32, max: f32) {
        self.release_at(position, max, Instant::now());
    }

    fn release_at(&mut self, position: f32, max: f32, now: Instant) {
        if let Self::Drag {
            touch: Some(touch), ..
        } = std::mem::take(self)
        {
            let speed = touch.release_speed(now);
            if speed.abs() >= MIN_FLING_SPEED && (speed > 0.0 && position < max || speed < 0.0 && position > 0.0) {
                *self = Self::Glide {
                    start: position,
                    target: position + speed / TOUCH_DRAG,
                    started: now,
                    wheel: false,
                };
            }
        }
    }

    pub(super) fn is_moving(&self) -> bool {
        matches!(self, Self::Glide { .. })
    }

    pub(super) fn advance_frame(&mut self, max: f32) -> Option<f32> {
        let Self::Glide { started, .. } = *self else {
            return None;
        };
        self.sample(started.elapsed(), max)
    }

    fn sample(&mut self, elapsed: Duration, max: f32) -> Option<f32> {
        let Self::Glide {
            start,
            target,
            wheel,
            ..
        } = *self
        else {
            return None;
        };
        let drag = if wheel { WHEEL_DRAG } else { TOUCH_DRAG };
        let remaining = (target - start) * (-drag * elapsed.as_secs_f32()).exp();
        let y = (target - remaining).clamp(0.0, max);
        let end = target.clamp(0.0, max);
        if (end - y).abs() <= STOP_DISTANCE {
            *self = Self::Idle;
            Some(end)
        } else {
            Some(y)
        }
    }
}

impl TouchVelocity {
    fn record(&mut self, distance: f32, now: Instant) {
        let dt = (now - self.last_move).as_secs_f32().max(0.001);
        self.last_move = now;
        self.drag_distance += distance.abs();
        if self.speed * distance < 0.0 {
            self.speed = 0.0;
        }
        let weight = 1.0 - (-dt / 0.04).exp();
        self.speed += (distance / dt - self.speed) * weight;
        self.speed = self.speed.clamp(-MAX_FLING_SPEED, MAX_FLING_SPEED);
    }

    fn release_speed(&self, now: Instant) -> f32 {
        if self.drag_distance < TOUCH_SLOP {
            return 0.0;
        }
        let pause = (now - self.last_move).as_secs_f32();
        self.speed * (1.0 - pause / 0.1).max(0.0)
    }
}
