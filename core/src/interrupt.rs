use crate::util::BitOps;

#[derive(Default)]
pub struct InterruptEnableRegister {
    register: u8,
}

impl InterruptEnableRegister {
    pub unsafe fn read_byte(&self, _: u16) -> u8 {
        self.register
    }
    pub unsafe fn write_byte(&mut self, _: u16, byte: u8) {
        self.register = byte & 0b_0001_1111;
    }

    pub fn v_blank_enabled(&self) -> bool {
        self.register.test_bit(0)
    }
    pub fn lcd_stat_enabled(&self) -> bool {
        self.register.test_bit(1)
    }
    pub fn timer_enabled(&self) -> bool {
        self.register.test_bit(2)
    }
    pub fn serial_enabled(&self) -> bool {
        self.register.test_bit(3)
    }
    pub fn joypad_enabled(&self) -> bool {
        self.register.test_bit(4)
    }
}

pub const INTERRUPT_VECTOR_V_BLANK: u16 = 0x0040;
pub const INTERRUPT_VECTOR_LCD_STAT: u16 = 0x0048;
pub const INTERRUPT_VECTOR_TIMER: u16 = 0x0050;
pub const INTERRUPT_VECTOR_SERIAL: u16 = 0x0058;
pub const INTERRUPT_VECTOR_JOYPAD: u16 = 0x0060;
