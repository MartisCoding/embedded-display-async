use embedded_hal::digital::OutputPin;
use super::super::interface::{DisplayInterface};

#[derive(Clone, Copy, Debug)]
pub enum SpiError<SPI, DC> {
    /// SPI bus error
    Spi(SPI),
    /// Data/command pin error
    Dc(DC),
}

pub struct SpiInterface<'a, DEVICE, DC>
where
    DEVICE: embedded_hal_async::spi::SpiDevice,
    DC: OutputPin
{
    device: DEVICE,
    dc: DC,
    buffer: &'a mut [u8]
}

impl<'a, DEVICE, DC> SpiInterface<'a, DEVICE, DC>
where
    DEVICE: embedded_hal_async::spi::SpiDevice,
    DC: OutputPin
{
    pub const fn new(device: DEVICE, dc: DC, buffer: &'a mut [u8]) -> Self {
        SpiInterface {
            device,
            dc,
            buffer
        }
    }
}

impl<DEVICE, DC> DisplayInterface for SpiInterface<'_, DEVICE, DC, > 
where
    DEVICE: embedded_hal_async::spi::SpiDevice,
    DC: OutputPin
{
    type Word = u8;
    type Error = SpiError<DEVICE::Error, DC::Error>;

    async fn command(&mut self, command: u8, args: &[u8]) -> Result<(), Self::Error> {
        self.dc.set_low().map_err(SpiError::Dc)?;
        self.device.write(&[command]).await.map_err(SpiError::Spi)?;
        self.dc.set_high().map_err(SpiError::Dc)?;
        self.device.write(args).await.map_err(SpiError::Spi)?;
        Ok(())
    }

    async fn write_pixels<const N: usize>(
        &mut self,
        pixels: impl IntoIterator<Item = [Self::Word; N]>,
    ) -> Result<(), Self::Error> {
        let mut arrays = pixels.into_iter();

        assert!(self.buffer.len() >= N);

        let mut done = false;
        while !done {
            let mut i = 0;
            for chunk in self.buffer.chunks_exact_mut(N) {
                if let Some(array) = arrays.next() {
                    let chunk: &mut [u8; N] = chunk.try_into().unwrap();
                    *chunk = array;
                    i += N;
                } else {
                    done = true;
                    break;
                };
            }
            self.device.write(&self.buffer[..i]).await.map_err(SpiError::Spi)?;
        }
        Ok(())
    }

    async fn write_repeated<const N: usize>(
        &mut self,
        pixel: [Self::Word; N],
        count: u32,
    ) -> Result<(), Self::Error> {
        let fill_count = core::cmp::min(count, (self.buffer.len() / N) as u32);
        let filled_len = fill_count as usize * N;
        for chunk in self.buffer[..filled_len].chunks_exact_mut(N) {
            let chunk: &mut [u8; N] = chunk.try_into().unwrap();
            *chunk = pixel;
        }

        let mut count = count;
        while count >= fill_count {
            self.device
                .write(&self.buffer[..filled_len]).await
                .map_err(SpiError::Spi)?;
            count -= fill_count;
        }
        if count != 0 {
            self.device
                .write(&self.buffer[..(count as usize * pixel.len())]).await
                .map_err(SpiError::Spi)?;
        }
        Ok(())
    }
}