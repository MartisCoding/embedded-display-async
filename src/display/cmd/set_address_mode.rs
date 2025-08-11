use super::Command;
use super::super::options::{ColorOrder, MemoryMapping, Orientation, RefreshOrder, VerticalRefreshOrder, HorizontalRefreshOrder, ModelOptions};

#[derive(Clone, Default, Copy, Debug, PartialEq, Eq)]
pub struct SetAddressMode(u8);

impl SetAddressMode {
    pub const fn new(
        color_order: ColorOrder,
        orientation: Orientation,
        refresh_order: RefreshOrder,
    ) -> Self {
        Self(0)
            .with_color_order(color_order)
            .with_orientation(orientation)
            .with_refresh_order(refresh_order)
    }
    
    #[must_use]
    pub const fn with_color_order(self, color_order: ColorOrder) -> Self {
        let mut result = self;
        match color_order {
            ColorOrder::Rgb => result.0 &= 0b1111_0111,
            ColorOrder::Bgr => result.0 |= 0b0000_1000,
        }
        result
    }
    
    #[must_use]
    pub const fn with_orientation(self, orientation: Orientation) -> Self {
        let mut result = self.0;
        result &= 0b0000_1111;
        
        let mapping = MemoryMapping::from_orientation(orientation);
        if mapping.reverse_rows {
            result |= 1 << 7;
        }
        if mapping.reverse_cols {
            result |= 1 << 6;
        }
        if mapping.swap_rows_and_cols {
            result |= 1 << 5;
        }
        Self(result)
    }
    
    #[must_use]
    pub const fn with_refresh_order(self, refresh_order: RefreshOrder) -> Self {
        let mut result = self;
        let value = match (
            refresh_order.vertical_refresh_order, 
            refresh_order.horizontal_refresh_order
        ) {
            (VerticalRefreshOrder::TopToBottom, HorizontalRefreshOrder::LeftToRight) => 0b0000_0000,
            (VerticalRefreshOrder::TopToBottom, HorizontalRefreshOrder::RightToLeft) => 0b0000_0100,
            (VerticalRefreshOrder::BottomToTop, HorizontalRefreshOrder::LeftToRight) => 0b0001_0000,
            (VerticalRefreshOrder::BottomToTop, HorizontalRefreshOrder::RightToLeft) => 0b0001_0100,
        };
        result.0 = (result.0 & 0b1110_1011) | value;
        
        result
    }
}

impl Command for SetAddressMode {
    fn instr(&self) -> u8 {
        0x36
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        buffer[0] = self.0;
        1
    }
}

impl From<&ModelOptions> for SetAddressMode {
    fn from(options: &ModelOptions) -> Self {
        Self::default()
            .with_color_order(options.color_order)
            .with_orientation(options.orientation)
            .with_refresh_order(options.refresh_order)
    }
}