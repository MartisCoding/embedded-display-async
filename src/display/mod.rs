use embedded_hal_async::delay::DelayNs;
use crate::display::cmd::SetAddressMode;
use crate::display::interface::InterfacePixelFormat;
use crate::display::options::{MemoryMapping, ModelOptions, Orientation, TearingEffect};

mod builder;
mod cmd;
mod interface;
mod models;
mod options;

pub use interface::DisplayInterface;
pub use models::Model;

pub struct Display<DI, MODEL, RST>
where
    DI: interface::DisplayInterface,
    MODEL: models::Model,
    RST: embedded_hal::digital::OutputPin,
{
    interface: DI,
    model: MODEL,
    rst: Option<RST>,
    options: ModelOptions,
    madctl: SetAddressMode,
    sleeping: bool,
}

impl <DI, MODEL, RST> Display<DI, MODEL, RST>
where
    DI: interface::DisplayInterface,
    MODEL: models::Model,
    MODEL::ColorFormat: InterfacePixelFormat<DI::Word>,
    RST: embedded_hal::digital::OutputPin,
{
    pub fn orientation(&self) -> Orientation {
        self.options.orientation
    }

    pub async fn set_orientation(
        &mut self, 
        new_orientation: Orientation
    ) -> Result<(), DI::Error> {
        self.options.orientation = new_orientation;
        self.model.update_options(&mut self.interface, &self.options).await
    }
    
    async fn set_address_window(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
    ) -> Result<(), DI::Error> {
        let mut offset = self.options.display_offset;
        let mapping = MemoryMapping::from(self.options.orientation);
        if mapping.reverse_cols {
            offset.0 = MODEL::FRAMEBUFFER_SIZE.0 - (self.options.display_size.0 + offset.0);
        }
        if mapping.reverse_rows {
            offset.1 = MODEL::FRAMEBUFFER_SIZE.1 - (self.options.display_size.1 + offset.1);
        }
        if mapping.swap_rows_and_cols {
            offset = (offset.1 , offset.0);
        }
        
        let (sx, sy, ex, ey) = (
            sx + offset.0,
            sy + offset.1,
            ex + offset.0,
            ey + offset.1,
            );
        MODEL::update_address_window(
            &mut self.interface,
            self.options.orientation.rotation,
            sx,
            sy,
            ex,
            ey
        ).await
    }
    
    pub async fn set_pixels<T>(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
        colors: T,
    ) -> Result<(), DI::Error>
    where
        T: IntoIterator<Item = MODEL::ColorFormat>,
    {
        self.set_address_window(sx, sy, ex, ey).await?;
        MODEL::write_memory_start(
            &mut self.interface
        ).await?;
        MODEL::ColorFormat::send_pixels(
            &mut self.interface,
            colors
        ).await
    }
    
    pub async fn set_pixel(
        &mut self,
        x: u16,
        y: u16,
        color: MODEL::ColorFormat,
    ) -> Result<(), DI::Error> {
        self.set_pixels(x, y, x, y, core::iter::once(color)).await
    }
    
    pub async fn set_vertical_scroll_region(
        &mut self,
        top_fixed_area: u16,
        bottom_fixed_area: u16,
    ) -> Result<(), DI::Error> {
        MODEL::set_vertical_scroll_region(
            &mut self.interface,
            top_fixed_area,
            bottom_fixed_area,
        ).await
    }
    
    pub async fn set_vertical_scroll_offset(
        &mut self,
        offset: u16,
    ) -> Result<(), DI::Error> {
        MODEL::set_vertical_scroll_offset(
            &mut self.interface,
            offset,
        ).await
    }
    
    pub fn release(self) -> (DI, MODEL, Option<RST>) {
        (self.interface, self.model, self.rst)
    }
    
    pub async fn set_tearing_effect(
        &mut self,
        tearing_effect: TearingEffect,
    ) -> Result<(), DI::Error> {
        MODEL::set_tearing_effects(
            &mut self.interface,
            tearing_effect,
            &self.options,
        ).await
    }
    
    pub async fn sleep<D: DelayNs>(&mut self, delay: &mut D) -> Result<(), DI::Error> {
        MODEL::sleep(&mut self.interface, delay).await?;
        self.sleeping = true;
        Ok(())
    }
    
    pub async fn wake<D: DelayNs>(&mut self, delay: &mut D) -> Result<(), DI::Error> {
        MODEL::wake(&mut self.interface, delay).await?;
        self.sleeping = false;
        Ok(())
    }
    
    pub fn is_sleeping(&self) -> bool {
        self.sleeping
    }
}
