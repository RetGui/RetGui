#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct NonNegativeF32(f32);

impl NonNegativeF32 {
    #[inline(always)]
    pub const fn new(value: f32) -> Option<Self> {
        if value >= 0.0 {
            Some(Self(value))
        } else if cfg!(debug_assertions) {
            None
        } else {
            Some(Self(0.0))
        }
    }

    #[inline(always)]
    pub const fn get(self) -> f32 {
        self.0
    }
}
