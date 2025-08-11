use super::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetScrollArea {
    tfa: u16,
    vsa: u16,
    bfa: u16
}

impl SetScrollArea {
    pub const fn new(tfa: u16, vsa: u16, bfa: u16) -> Self {
        Self { tfa, vsa, bfa }
    }
}

impl Command for SetScrollArea {
    fn instr(&self) -> u8 {
        0x33
    }

    fn fill_params(&self, buffer: &mut [u8]) -> usize {
        let tfa_bytes = self.tfa.to_le_bytes();
        let vsa_bytes = self.vsa.to_le_bytes();
        let bfa_bytes = self.bfa.to_le_bytes();
        
        buffer[0] = tfa_bytes[0];
        buffer[1] = tfa_bytes[1];
        buffer[2] = vsa_bytes[0];
        buffer[3] = vsa_bytes[1];
        buffer[4] = bfa_bytes[0];
        buffer[5] = bfa_bytes[1];
        
        6
    }
}