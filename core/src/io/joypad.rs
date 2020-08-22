const JOYPAD_REGISTER_P1: u16 = 0xFF00;

#[derive(Default)]
pub struct Registers;

#[derive(Default)]
pub struct Joypad {
    pub registers: Registers,
}

impl Joypad {
    pub unsafe fn read_byte(&self, _address: u16) -> u8 {
        // TODO
        0
    }
    pub unsafe fn write_byte(&mut self, __address: u16, _byte: u8) {
        // TODO
    }
}
