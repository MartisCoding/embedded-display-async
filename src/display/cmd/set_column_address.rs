use super::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetColumnAddress {
    start_column: u16,
    end_column: u16,
}

impl SetColumnAddress {
    pub const fn new(start_column: u16, end_column: u16) -> SetColumnAddress {
        SetColumnAddress { start_column, end_column }
    }
}

impl Command for SetColumnAddress {
    fn instr(&self) -> u8 {
        0x2A
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        buffer[0..2].copy_from_slice(&self.start_column.to_be_bytes());
        buffer[2..4].copy_from_slice(&self.end_column.to_be_bytes());
        4
    }
}