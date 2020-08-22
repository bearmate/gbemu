const SERIAL_REGISTER_SB: u16 = 0xFF01;
const SERIAL_REGISTER_SC: u16 = 0xFF02;

#[derive(Default)]
pub struct Registers;

#[derive(Default)]
pub struct Serial {
    pub registers: Registers,
}

impl Serial {
    pub unsafe fn read_byte(&self, _address: u16) -> u8 {
        // TODO
        0
    }
    pub unsafe fn write_byte(&mut self, _address: u16, _byte: u8) {
        // TODO
    }
}
