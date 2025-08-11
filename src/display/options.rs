
pub use super::options::orientation::{Orientation, MemoryMapping, Rotation, InvalidAngleError};
use super::models::Model;
mod orientation;

#[derive(Clone)]
pub struct ModelOptions {
    pub color_order: ColorOrder,
    pub orientation: Orientation,
    pub invert_colors: ColorInversion,
    pub refresh_order: RefreshOrder,
    pub display_size: (u16, u16),
    pub display_offset: (u16, u16),
}

impl ModelOptions{
    pub fn full_size<M: Model>() -> Self {
        Self {
            color_order: ColorOrder::default(),
            orientation: Orientation::default(),
            invert_colors: ColorInversion::default(),
            refresh_order: RefreshOrder::default(),
            display_size: M::FRAMEBUFFER_SIZE,
            display_offset: (0, 0),
        }
    }
    
    pub fn with_all(
        display_size: (u16, u16),
        display_offset: (u16, u16),
    ) -> Self {
        Self {
            color_order: ColorOrder::default(),
            orientation: Orientation::default(),
            invert_colors: ColorInversion::default(),
            refresh_order: RefreshOrder::default(),
            display_size,
            display_offset,
        }
    }
    
    pub(crate) fn display_size(&self) -> (u16, u16) {
        if self.orientation.rotation.is_horizontal() {
            self.display_size
        } else {
            (self.display_size.1, self.display_size.0)
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorInversion {
    Normal,
    Inverted,
}

impl Default for ColorInversion {
    fn default() -> Self {
        ColorInversion::Normal
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum VerticalRefreshOrder {
    TopToBottom,
    BottomToTop,
}

impl VerticalRefreshOrder {
    #[must_use]
    pub const fn flip(self) -> Self {
        match self { 
            Self::TopToBottom => Self::BottomToTop,
            Self::BottomToTop => Self::TopToBottom,
        }
    }
}

impl Default for VerticalRefreshOrder {
    fn default() -> Self {
        VerticalRefreshOrder::TopToBottom
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HorizontalRefreshOrder {
    LeftToRight,
    RightToLeft,
}

impl HorizontalRefreshOrder {
    #[must_use]
    pub const fn flip(self) -> Self {
        match self {
            Self::LeftToRight => Self::RightToLeft,
            Self::RightToLeft => Self::LeftToRight,
        }
    }
}

impl Default for HorizontalRefreshOrder {
    fn default() -> Self {
        HorizontalRefreshOrder::LeftToRight
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RefreshOrder {
    pub vertical_refresh_order: VerticalRefreshOrder,
    pub horizontal_refresh_order: HorizontalRefreshOrder,
}

impl Default for RefreshOrder {
    fn default() -> Self {
        Self {
            vertical_refresh_order: VerticalRefreshOrder::default(),
            horizontal_refresh_order: HorizontalRefreshOrder::default(),
        }
    }
}

impl RefreshOrder {
    pub const fn new(
        vertical_refresh_order: VerticalRefreshOrder,
        horizontal_refresh_order: HorizontalRefreshOrder,
    ) -> Self {
        Self {
            vertical_refresh_order,
            horizontal_refresh_order,
        }
    }
    
    #[must_use]
    pub const fn flip_vertical(self) -> Self {
        Self {
            vertical_refresh_order: self.vertical_refresh_order.flip(),
            ..self
        }
    }
    
    #[must_use]
    pub const fn flip_horizontal(self) -> Self {
        Self {
            horizontal_refresh_order: self.horizontal_refresh_order.flip(),
            ..self
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TearingEffect {
    Off,
    Vertical,
    HorizontalAndVertical,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ColorOrder {
    Rgb,
    Bgr
}

impl Default for ColorOrder {
    fn default() -> Self {
        ColorOrder::Rgb
    }
}