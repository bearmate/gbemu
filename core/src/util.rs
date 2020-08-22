pub fn bit(val: u8, index: u8) -> bool {
    (val & (1 << index)) != 0
}
