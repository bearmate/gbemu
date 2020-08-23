pub trait BitOps {
    fn test_bit(&self, index: u8) -> bool;
    fn set_bit(&mut self, index: u8);
    fn reset_bit(&mut self, index: u8);
    fn switch_bit(&mut self, index: u8);
}

impl BitOps for u8 {
    fn test_bit(&self, index: u8) -> bool {
        (*self & (1 << index)) != 0
    }
    fn set_bit(&mut self, index: u8) {
        *self = (1 << index) | *self;
    }
    fn reset_bit(&mut self, index: u8) {
        *self = ((1 << index) ^ 0xFF) & *self;
    }
    fn switch_bit(&mut self, index: u8) {
        if self.test_bit(index) {
            self.reset_bit(index);
        } else {
            self.set_bit(index);
        }
    }
}
