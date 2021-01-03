use bitflags::bitflags;

bitflags! {
    #[derive(Default)]
    struct InterruptFlags: u8 {
        const V_BLANK = 0b_0000_0001;
        const LCD_STAT = 0b_0000_0010;
        const TIMER = 0b_0000_0100;
        const SERIAL = 0b_0000_1000;
        const JOYPAD = 0b_0001_0000;

        const READ_MASK = 0b_0001_1111;
        const WRITE_MASK = 0b_0001_1111;
    }
}

#[derive(Default)]
pub struct InterruptEnable(InterruptFlags);

impl InterruptEnable {
    pub fn read(&self) -> u8 {
        (self.0 & InterruptFlags::READ_MASK).bits()
    }
    pub fn write(&mut self, byte: u8) {
        self.0
            .insert(InterruptFlags::from_bits_truncate(byte) & InterruptFlags::WRITE_MASK);
    }
}

#[derive(Default)]
pub struct InterruptFlag(InterruptFlags);

impl InterruptFlag {
    pub fn read(&self) -> u8 {
        (self.0 & InterruptFlags::READ_MASK).bits()
    }
    pub fn write(&mut self, byte: u8) {
        self.0
            .insert(InterruptFlags::from_bits_truncate(byte) & InterruptFlags::WRITE_MASK);
    }
}

#[derive(Default)]
pub struct InterruptRegister {
    pub r#if: InterruptFlag,
    pub ie: InterruptEnable,
}
