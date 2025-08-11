use embedded_graphics_core::pixelcolor::RgbColor;
use super::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetPixelFormat(PixelFormat);

impl SetPixelFormat {
    pub const fn new(pixel_format: PixelFormat) -> Self {
        SetPixelFormat(pixel_format)
    }
}

impl Command for SetPixelFormat {
    fn instr(&self) -> u8 {
        0x3A
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        buffer[0] = self.0.as_8();
        1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BitsPerPixel {
    Three = 0b001,
    Eight = 0b010,
    Twelve = 0b011,
    Sixteen = 0b101,
    Eighteen = 0b110,
    TwentyFour = 0b111,
}

impl BitsPerPixel {
    pub const fn from_rgb_color<C: RgbColor>() -> Self {
        let bpp = C::MAX_R.trailing_ones() + C::MAX_G.trailing_ones() + C::MAX_B.trailing_ones();

        match bpp {
            3 => Self::Three,
            8 => Self::Eight,
            12 => Self::Twelve,
            16 => Self::Sixteen,
            18 => Self::Eighteen,
            24 => Self::TwentyFour,
            _ => panic!("Invalid RgbColor bits per pixel"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelFormat {
    dpi: BitsPerPixel,
    dbi: BitsPerPixel,
}

impl PixelFormat {
    pub const fn new(dpi: BitsPerPixel, dbi: BitsPerPixel) -> Self {
        Self { dpi, dbi }
    }

    pub const fn with_all(bpp: BitsPerPixel) -> Self {
        Self {
            dpi: bpp,
            dbi: bpp
        }
    }

    pub fn as_8(&self) -> u8 {
        (self.dpi as u8) << 4 | (self.dbi as u8)
    }
}