use super::Command;
use super::super::options::ColorInversion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetInvertMode(ColorInversion);

impl SetInvertMode {
    pub fn new(color_inversion: ColorInversion) -> Self {
        SetInvertMode(color_inversion)
    }
}

impl Command for SetInvertMode {
    fn instr(&self) -> u8 {
        match self.0 {
            ColorInversion::Normal => 0x20,
            ColorInversion::Inverted => 0x21,
        }
    }

    fn fill_params(&self, _buffer: &mut [u8]) -> usize {
        0
    }
}