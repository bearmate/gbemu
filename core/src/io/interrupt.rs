const INTERRUPT_REGISTER_IF: u16 = 0xFF0F;

#[derive(Default)]
pub struct Registers;

#[derive(Default)]
pub struct Interrupt {
    registers: Registers,
}

impl Interrupt {
    pub unsafe fn read_byte(&self, _address: u16) -> u8 {
        todo!("Interrupt handling needed")
    }
    pub unsafe fn write_byte(&mut self, _address: u16, _byte: u8) {
        todo!("Interrupt handling needed")
    }

    pub fn trigger_lcd_stat(&mut self) {
        //todo!()
    }
    pub fn trigger_vblank(&mut self) {
        //todo!()
    }
    pub fn trigger_hblank(&mut self) {
        //todo!()
    }

    pub fn reset_lcd_stat(&mut self) {
        //todo!()
    }
    pub fn reset_vblank(&mut self) {
        //todo!()
    }
    pub fn reset_hblank(&mut self) {
        //todo!()
    }
}
