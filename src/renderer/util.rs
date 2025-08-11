

pub struct BoundingBox {
    x1: u16,
    y1: u16,
    x2: u16,
    y2: u16,
}

impl BoundingBox {
    pub const fn new(x1: u16, y1: u16, x2: u16, y2: u16) -> Self {
        Self { x1, y1, x2, y2 }
    }
}