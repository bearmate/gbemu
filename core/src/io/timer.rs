const TIMER_REGISTER_DIV: u16 = 0xFF04;
const TIMER_REGISTER_TIMA: u16 = 0xFF05;
const TIMER_REGISTER_TMA: u16 = 0xFF06;
const TIMER_REGISTER_TAC: u16 = 0xFF07;

#[derive(Default)]
pub struct Registers;

#[derive(Default)]
pub struct Timer {
    pub registers: Registers,
}

impl Timer {
    pub unsafe fn read_byte(&self, _address: u16) -> u8 {
        // TODO
        0
    }
    pub unsafe fn write_byte(&mut self, _address: u16, _byte: u8) {
        // TODO
    }
}
