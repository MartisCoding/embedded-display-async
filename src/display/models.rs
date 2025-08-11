mod ili9341;
mod ili934x;

use embedded_graphics_core::pixelcolor::RgbColor;
use embedded_hal_async::delay::DelayNs;
use super::builder::ConfigurationError;
use super::cmd;
use super::cmd::{DisplayInterfaceExt, SetAddressMode};
use super::interface::DisplayInterface;
use super::options::{ModelOptions, Rotation, TearingEffect};

pub trait Model {
    type ColorFormat: RgbColor;
    const FRAMEBUFFER_SIZE: (u16, u16);
    const RESET_DURATION: u32 = 10;

    async fn init<DELAY, DI> (
        &mut self,
        di: &mut DI,
        delay: &mut DELAY,
        options: &ModelOptions,
    ) -> Result<SetAddressMode, ModelInitError<DI::Error>>
    where
        DI: DisplayInterface,
        DELAY: DelayNs;

    async fn update_address_window<DI>(
        di: &mut DI,
        _rotation: Rotation,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        di.write_command(cmd::SetColumnAddress::new(sx, ex)).await?;
        di.write_command(cmd::SetPageAddress::new(sy, ey)).await
    }

    async fn sleep<DI, DELAY>(
        di: &mut DI,
        delay: &mut DELAY,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
        DELAY: DelayNs,
    {
        di.write_command(cmd::EnterSleepMode).await?;
        delay.delay_us(120_000).await;
        Ok(())
    }

    async fn wake<DI, DELAY>(
        di: &mut DI,
        delay: &mut DELAY,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
        DELAY: DelayNs,
    {
        di.write_command(cmd::ExitSleepMode).await?;
        delay.delay_us(120_000).await;
        Ok(())
    }

    async fn write_memory_start<DI>(
        di: &mut DI,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        di.write_command(cmd::WriteMemoryStart).await
    }

    async fn software_reset<DI>(
        di: &mut DI,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        di.write_command(cmd::SoftReset).await
    }

    async fn update_options<DI>(
        &self,
        di: &mut DI,
        options: &ModelOptions,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        let madctl = SetAddressMode::from(options);
        di.write_command(madctl).await
    }

    async fn set_tearing_effects<DI>(
        di: &mut DI,
        tearing_effect: TearingEffect,
        _options: &ModelOptions,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        di.write_command(cmd::SetTearingEffect::new(tearing_effect)).await
    }

    async fn set_vertical_scroll_region<DI>(
        di: &mut DI,
        top_fixed_area: u16,
        bottom_fixed_area: u16,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        let rows = Self::FRAMEBUFFER_SIZE.1;

        let vscrdef = if top_fixed_area + bottom_fixed_area > rows {
            cmd::SetScrollArea::new(rows, 0, 0)
        } else {
            cmd::SetScrollArea::new(
                top_fixed_area,
                rows - top_fixed_area - bottom_fixed_area,
                bottom_fixed_area,
            )
        };

        di.write_command(vscrdef).await
    }

    async fn set_vertical_scroll_offset<DI>(
        di: &mut DI,
        offset: u16,
    ) -> Result<(), DI::Error>
    where
        DI: DisplayInterface,
    {
        let vscad = cmd::SetScrollStart::new(offset);
        di.write_command(vscad).await
    }
}

pub enum ModelInitError<DiError> {
    Interface(DiError),
    InvalidConfiguration(ConfigurationError)
}

impl<DiError> From<DiError> for ModelInitError<DiError> {
    fn from(err: DiError) -> Self {
        ModelInitError::Interface(err)
    }
}