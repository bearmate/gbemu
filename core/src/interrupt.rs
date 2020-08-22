#[derive(Default)]
pub struct InterruptRegister;

impl InterruptRegister {
    pub fn new() -> InterruptRegister {
        InterruptRegister
    }

    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        todo!()
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        todo!()
    }
}
