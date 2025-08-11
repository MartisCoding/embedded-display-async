use super::Command;
use super::super::options::TearingEffect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetTearingEffect(TearingEffect);

impl SetTearingEffect {
    pub fn new(tearing_effect: TearingEffect) -> Self {
        SetTearingEffect(tearing_effect)
    }
}

impl Command for SetTearingEffect {
    fn instr(&self) -> u8 {
        match self.0 {
            TearingEffect::Off => 0x34,
            TearingEffect::Vertical => 0x35,
            TearingEffect::HorizontalAndVertical => 0x35,
        }
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        match self.0 {
            TearingEffect::Off => 0,
            TearingEffect::Vertical => {
                buffer[0] = 0x0;
                1
            },
            TearingEffect::HorizontalAndVertical => {
                buffer[0] = 0x1;
                1
            }
        }
    }
}