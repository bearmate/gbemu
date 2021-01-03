use bitflags::bitflags;

#[derive(Default)]
pub struct DividerRegister(u8);

impl DividerRegister {
    pub fn read(&self) -> u8 {
        self.0
    }
    pub fn write(&mut self, _: u8) {
        // writing any value to the divider register resets it to 0
        self.0 = 0;
    }
}

#[derive(Default)]
pub struct TimerCounter(u8);

impl TimerCounter {
    pub fn read(&self) -> u8 {
        self.0
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

#[derive(Default)]
pub struct TimerModulo(u8);

impl TimerModulo {
    pub fn read(&self) -> u8 {
        self.0
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

bitflags! {
    #[derive(Default)]
    struct TimerControlFlags: u8 {
        const TIMER_ENABLE = 0b_0000_0100;
        const INPUT_CLOCK_SELECT_0 = 0b_0000_0001;
        const INPUT_CLOCK_SELECT_1 = 0b_0000_0010;

        const READ_MASK = 0b_0000_0111;
        const WRITE_MASK = 0b_0000_0111;
    }
}

#[derive(Default)]
pub struct TimerControl(TimerControlFlags);

impl TimerControl {
    pub fn read(&self) -> u8 {
        (self.0 & TimerControlFlags::READ_MASK).bits()
    }
    pub fn write(&mut self, byte: u8) {
        self.0
            .insert(TimerControlFlags::from_bits_truncate(byte) & TimerControlFlags::WRITE_MASK);
    }
}

#[derive(Default)]
pub struct TimerRegister {
    pub div: DividerRegister,
    pub tima: TimerCounter,
    pub tma: TimerModulo,
    pub tac: TimerControl,
}

// TODO: implement timer functionality
