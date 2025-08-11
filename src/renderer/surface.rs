use core::sync::atomic::{AtomicU16, AtomicU8, Ordering};
use super::util::BoundingBox;

pub struct Surface {
    bounding_box: BoundingBox,
    layer: u8,
}

static mut IDENTIFIER: AtomicU16 = AtomicU16::new(0);

pub struct SID(u16);

impl SID {
    pub fn identify() -> Self {
        Self {
            0: unsafe {IDENTIFIER.fetch_add(1, Ordering::Acquire)}
        }
    }
}