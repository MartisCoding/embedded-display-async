use embedded_hal::spi;
use embedded_hal::spi::Operation;

const CMD_Z1: u8 = 0xB0;
const CMD_Z2: u8 = 0xC0;
const CMD_X:  u8 = 0x90;
const CMD_Y:  u8 = 0xD0;

pub struct TouchSensor<SPI, EXTI>
where
    SPI: embedded_hal_async::spi::SpiDevice<u16>,
    EXTI: embedded_hal_async::digital::Wait,
{
    interface: SPI,
    exti: EXTI,
}

impl<SPI, EXTI> TouchSensor<SPI, EXTI>
where
    SPI: embedded_hal_async::spi::SpiDevice<u16>,
    EXTI: embedded_hal_async::digital::Wait,{



    /// PROVIDING SPI-DEVICE HERE YOU MUST ENSURE THAT ITS CS STATE IS SET TO HIGH
    pub const fn new(interface: SPI, exti: EXTI) -> Self {
        Self { interface, exti }
    }

    async fn read_raw_all<const Z_THRESHOLD: i32>(&mut self) -> Result<Touch, TouchSensorError<SPI::Error>> {
        let mut z1 = [0u16; 1];
        let mut z2 = [0u16; 1];
        let mut x1 = [0u16; 1];
        let mut x2 = [0u16; 1];
        let mut x3 = [0u16; 1];
        let mut y1 = [0u16; 1];
        let mut y2 = [0u16; 1];
        let mut y3 = [0u16; 1];

        self.interface.transaction(
            &mut [
                Operation::Transfer(&mut z1, &[CMD_Z1 as u16]),
                Operation::Transfer(&mut z2, &[CMD_Z2 as u16]),
                Operation::Transfer(&mut x1, &[CMD_X as u16]),
                Operation::Transfer(&mut y1, &[CMD_Y as u16]),
                Operation::Transfer(&mut x2, &[CMD_X as u16]),
                Operation::Transfer(&mut y2, &[CMD_Y as u16]),
                Operation::Transfer(&mut x3, &[CMD_X as u16]),
                Operation::Transfer(&mut y3, &[CMD_Y as u16]),]
        ).await.map_err(TouchSensorError::SPI)?;
        
        let z1 = (z1[0] >> 3) as i32;
        let z2 = (z2[0] >> 3) as i32;
        let z = z1 + 4095 - z2;
        if z >= Z_THRESHOLD {
            Ok(Touch{
                x: (x1[0] as u32 + x2[0] as u32 + x3[0])
            })
        }
    }
}

pub enum TouchSensorError<SpiErr> {
    SPI(SpiErr),
    UnderThreshold,
}

pub struct Touch {
    pub x: u16,
    pub y: u16,
}

impl Touch {
    pub const fn into_slice_with_rotation(self, rotation: u8) -> [u16; 2] {
        match rotation {
            0 => [4095 - self.y, self.x],
            1 => [self.x, self.y],
            2 => [self.y, 4095 - self.x],
            3 => [4095 - self.x, 4095 - self.y],
            _ => unreachable!()
        }
    }
}