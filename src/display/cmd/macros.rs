

macro_rules! cmd {
    (
        #[doc = $tt:tt]
        $instr_name:ident,
        $instr:expr
    ) => {
        #[doc = $tt]
        pub struct $instr_name;

        impl Command for $instr_name {
            fn instr(&self) -> u8 {
                $instr
            }

            fn fill_params(&self, _buffer: &mut [u8]) -> usize {
                0
            }
        }
    };
}