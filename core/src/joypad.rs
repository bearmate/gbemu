use bitflags::bitflags;

bitflags! {
    #[derive(Default)]
    struct JoypadFlags: u8 {
        /// Input Right or Button A (read-only)
        const P10 = 0b_0000_0001;
        /// Input Left or Button B (read-only)
        const P11 = 0b_0000_0010;
        /// Input Up or Select (read-only)
        const P12 = 0b_0000_0100;
        /// Input Down or Start (read-only)
        const P13 = 0b_0000_1000;
        /// Select direction keys
        const P14 = 0b_0001_0000;
        /// Select button keys
        const P15 = 0b_0010_0000;

        const READ_MASK = 0b_0011_1111;
        const WRITE_MASK = 0b_0011_0000;
    }
}

#[derive(Default)]
pub struct Joypad(JoypadFlags);

impl Joypad {
    pub fn read(&self) -> u8 {
        (self.0 & JoypadFlags::READ_MASK).bits()
    }
    pub fn write(&mut self, byte: u8) {
        self.0
            .insert(JoypadFlags::from_bits_truncate(byte) & JoypadFlags::WRITE_MASK);
    }
}

#[derive(Default)]
pub struct JoypadRegister {
    pub joyp: Joypad,
}

// TODO: implement joypad support
