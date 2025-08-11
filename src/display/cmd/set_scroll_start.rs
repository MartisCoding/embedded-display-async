use super::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetScrollStart(u16);

impl SetScrollStart {
    pub const fn new(offset: u16) -> Self {
        Self(offset)
    }
}

impl Command for SetScrollStart {
    fn instr(&self) -> u8 {
        0x37
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        let bytes = self.0.to_be_bytes();
        buffer[0] = bytes[0];
        buffer[1] = bytes[1];
        
        2
    }
}