#[macro_use]
pub(crate) mod macros;
mod set_address_mode;
pub use set_address_mode::*;
mod set_column_address;
pub use set_column_address::*;
mod set_invert_mode;
pub use set_invert_mode::*;
mod set_page_address;
pub use set_page_address::*;
mod set_pixel_format;
pub use set_pixel_format::*;
mod set_scroll_area;
pub use set_scroll_area::*;
mod set_scroll_start;
pub use set_scroll_start::*;
mod set_tearing_effect;
pub use set_tearing_effect::*;

use super::interface::DisplayInterface;



pub trait Command {
    fn instr(&self) -> u8;
    
    fn fill_params(&self, buffer: &mut [u8]) -> usize;
}


pub trait DisplayInterfaceExt: DisplayInterface {
    async fn write_command(
        &mut self,
        command: impl Command,
    ) -> Result<(), Self::Error> {
        let mut param_bytes: [u8; 16] = [0; 16];
        let n = command.fill_params(&mut param_bytes);
        self.write_raw(command.instr(), &param_bytes[..n]).await
    }
    
    async fn write_raw(
        &mut self,
        instr: u8,
        args: &[u8],
    ) -> Result<(), Self::Error> {
        self.command(
            instr,
            args
        ).await
    }
}

impl<T: DisplayInterface> DisplayInterfaceExt for T {}


cmd!(
    /// Software Reset
    SoftReset,
    0x01
);
cmd!(
    /// Enter Sleep Mode
    EnterSleepMode,
    0x10
);
cmd!(
    /// Exit Sleep Mode
    ExitSleepMode,
    0x11
);
cmd!(
    /// Enter Partial Mode
    EnterPartialMode,
    0x12
);
cmd!(
    /// Enter Normal Mode
    EnterNormalMode,
    0x13
);
cmd!(
    /// Turn Display Off
    SetDisplayOff,
    0x28
);

cmd!(
    /// Turn Display On
    SetDisplayOn,
    0x29
);
cmd!(
    /// Exit Idle Mode
    ExitIdleMode,
    0x38
);
cmd!(
    /// Enter Idle Mode
    EnterIdleMode,
    0x39
);
// dcs_basic_command!(
//     /// Turn off Color Invert Mode
//     ExitInvertMode,
//     0x21
// );
// dcs_basic_command!(
//     /// Turn on Color Invert Mode
//     EnterInvertMode,
//     0x20
// );
cmd!(
    /// Initiate Framebuffer Memory Write
    WriteMemoryStart,
    0x2C
);