use super::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetPageAddress {
    start_row: u16,
    end_row: u16,
}

impl SetPageAddress {
    pub const fn new(start_row: u16, end_row: u16) -> Self {
        Self {
            start_row,
            end_row,
        }
    }
}

impl Command for SetPageAddress {
    fn instr(&self) -> u8 {
        0x2B
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        buffer[0..2].copy_from_slice(&self.start_row.to_be_bytes());
        buffer[2..4].copy_from_slice(&self.end_row.to_be_bytes());
        4
    }
}