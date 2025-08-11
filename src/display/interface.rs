use embedded_graphics_core::pixelcolor::{Rgb565, Rgb666, RgbColor};

mod spi_interface;

pub trait DisplayInterface {
    type Word: Copy;

    type Error: core::fmt::Debug;

    async fn command(&mut self, cmd: u8, args: &[u8]) -> Result<(), Self::Error>;

    async fn write_pixels<const N: usize>(
        &mut self,
        pixels: impl IntoIterator<Item = [Self::Word; N]>,
    ) -> Result<(), Self::Error>;

    async fn write_repeated<const N: usize>(
        &mut self,
        pixel: [Self::Word; N],
        count: u32,
    ) -> Result<(), Self::Error>;
}

fn rgb565_to_bytes(pixel: Rgb565) -> [u8; 2] {
    embedded_graphics_core::pixelcolor::raw::ToBytes::to_be_bytes(pixel)
}
fn rgb565_to_u16(pixel: Rgb565) -> [u16; 1] {
    [u16::from_ne_bytes(
        embedded_graphics_core::pixelcolor::raw::ToBytes::to_ne_bytes(pixel),
    )]
}
fn rgb666_to_bytes(pixel: Rgb666) -> [u8; 3] {
    [pixel.r(), pixel.g(), pixel.b()].map(|x| x << 2)
}

pub trait InterfacePixelFormat<Word> {
    async fn send_pixels<DI: DisplayInterface<Word = Word>> (
        di: &mut DI,
        pixels: impl IntoIterator<Item = Self>,
    ) -> Result<(), DI::Error>;

    async fn send_repeated_pixels<DI: DisplayInterface<Word = Word>> (
        di: &mut DI,
        pixel: Self,
        count: u32,
    ) -> Result<(), DI::Error>;
}

impl InterfacePixelFormat<u8> for Rgb565 {
    async fn send_pixels<DI: DisplayInterface<Word=u8>>(di: &mut DI, pixels: impl IntoIterator<Item=Self>) -> Result<(), DI::Error> {
        di.write_pixels(
            pixels.into_iter().map(rgb565_to_bytes)
        ).await
    }

    async fn send_repeated_pixels<DI: DisplayInterface<Word=u8>>(di: &mut DI, pixel: Self, count: u32) -> Result<(), DI::Error> {
        di.write_repeated(
            rgb565_to_bytes(pixel), count
        ).await
    }
}

impl InterfacePixelFormat<u8> for Rgb666 {
    async fn send_pixels<DI: DisplayInterface<Word=u8>>(di: &mut DI, pixels: impl IntoIterator<Item=Self>) -> Result<(), DI::Error> {
        di.write_pixels(
            pixels.into_iter().map(rgb666_to_bytes)
        ).await
    }

    async fn send_repeated_pixels<DI: DisplayInterface<Word=u8>>(di: &mut DI, pixel: Self, count: u32) -> Result<(), DI::Error> {
        di.write_repeated(
            rgb666_to_bytes(pixel), count
        ).await
    }
}

impl InterfacePixelFormat<u16> for Rgb565 {
    async fn send_pixels<DI: DisplayInterface<Word=u16>>(di: &mut DI, pixels: impl IntoIterator<Item=Self>) -> Result<(), DI::Error> {
        di.write_pixels(
            pixels.into_iter().map(rgb565_to_u16)
        ).await
    }

    async fn send_repeated_pixels<DI: DisplayInterface<Word=u16>>(di: &mut DI, pixel: Self, count: u32) -> Result<(), DI::Error> {
        di.write_repeated(
            rgb565_to_u16(pixel), count
        ).await
    }
}
