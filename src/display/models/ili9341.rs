use embedded_graphics_core::pixelcolor::{Rgb565, Rgb666};
use embedded_hal_async::delay::DelayNs;
use super::cmd::{BitsPerPixel, PixelFormat, SetAddressMode};
use super::super::interface::DisplayInterface;
use super::super::models::{Model, ModelInitError};
use super::super::options::ModelOptions;

pub struct ILI9341Rgb565;

pub struct ILI9341Rgb666;

impl Model for ILI9341Rgb565 {
    type ColorFormat = Rgb565;
    const FRAMEBUFFER_SIZE: (u16, u16) = (240, 320);
    

    async fn init<DELAY, DI>(&mut self, di: &mut DI, delay: &mut DELAY, options: &ModelOptions) -> Result<SetAddressMode, ModelInitError<DI::Error>>
    where
        DI: DisplayInterface,
        DELAY: DelayNs,
    {
        // Since lib will work with async interfaces SPI; No interface kind check;
        let pf = PixelFormat::with_all(BitsPerPixel::from_rgb_color::<Self::ColorFormat>());
        super::ili934x::init_common(
            di,
            delay,
            options,
            pf
        ).await.map_err(Into::into)
    }
}

impl Model for ILI9341Rgb666 {
    type ColorFormat = Rgb666;
    const FRAMEBUFFER_SIZE: (u16, u16) = (240, 320);

    async fn init<DELAY, DI>(&mut self, di: &mut DI, delay: &mut DELAY, options: &ModelOptions) -> Result<SetAddressMode, ModelInitError<DI::Error>>
    where
        DI: DisplayInterface,
        DELAY: DelayNs,
    {
        let pf = PixelFormat::with_all(BitsPerPixel::from_rgb_color::<Self::ColorFormat>());
        super::ili934x::init_common(
            di,
            delay,
            options,
            pf
        ).await.map_err(Into::into)
    }
}