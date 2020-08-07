
pub struct InterruptRegister;

impl InterruptRegister {
    pub fn new() -> InterruptRegister {
        InterruptRegister
    }

    pub fn read(&self) -> u8 {
        unimplemented!()
    }
    pub fn write(&mut self, _byte: u8) {
        unimplemented!()
    }
}
