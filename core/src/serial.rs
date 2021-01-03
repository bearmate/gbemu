use bitflags::bitflags;

#[derive(Default)]
pub struct SerialTransferData(u8);

impl SerialTransferData {
    pub fn read(&self) -> u8 {
        self.0
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

bitflags! {
    #[derive(Default)]
    struct SerialTransferControlFlags: u8 {
        /// 0 = no transfer is in progress or requested ; 1 = transfer is in progress or requested
        const TRANSFER_START = 0b_1000_0000;
        /// 0 = external clock ; 1 = internal clock
        const SHIFT_CLOCK = 0b_0000_0001;

        const READ_MASK = 0b_1000_0001;
        const WRITE_MASK = 0b_1000_0001;
    }
}

#[derive(Default)]
pub struct SerialTransferControl(SerialTransferControlFlags);

impl SerialTransferControl {
    pub fn read(&self) -> u8 {
        (self.0 & SerialTransferControlFlags::READ_MASK).bits()
    }
    pub fn write(&mut self, byte: u8) {
        self.0.insert(
            SerialTransferControlFlags::from_bits_truncate(byte)
                & SerialTransferControlFlags::WRITE_MASK,
        );
    }
}

#[derive(Default)]
pub struct SerialRegister {
    pub sb: SerialTransferData,
    pub sc: SerialTransferControl,
}

// TODO: implement serial transfer
