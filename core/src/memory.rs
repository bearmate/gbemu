use crate::mmu::memory_map::*;

pub const WRAM_0_SIZE: usize = (WRAM_0_END - WRAM_0_START + 1) as usize;
pub const WRAM_N_SIZE: usize = (WRAM_N_END - WRAM_N_START + 1) as usize;

pub struct BootRom {
    mem: [u8; 256],
    pub enabled: bool,
}

impl Default for BootRom {
    fn default() -> Self {
        let bytes = include_bytes!("./../dmg_boot.bin");
        BootRom {
            mem: bytes.clone(),
            enabled: true,
        }
    }
}

impl BootRom {
    pub fn read(&self, address: usize) -> u8 {
        self.mem[address]
    }
}

pub struct WorkRam {
    bank_0: [u8; WRAM_0_SIZE],
    bank_1: [u8; WRAM_N_SIZE],
}

impl Default for WorkRam {
    fn default() -> Self {
        WorkRam {
            bank_0: [0u8; WRAM_0_SIZE],
            bank_1: [0u8; WRAM_N_SIZE],
        }
    }
}

impl WorkRam {
    pub fn read_fixed_bank(&self, address: usize) -> u8 {
        self.bank_0[address]
    }
    pub fn read_switchable_bank(&self, address: usize) -> u8 {
        // DMG does not support switchable WRAM banks: map always to bank1
        self.bank_1[address]
    }
    pub fn write_fixed_bank(&mut self, address: usize, byte: u8) {
        self.bank_0[address] = byte;
    }
    pub fn write_switchable_bank(&mut self, address: usize, byte: u8) {
        // DMG does not support switchable WRAM banks: map always to bank1
        self.bank_1[address] = byte;
    }
}

pub struct HighRam {
    mem: [u8; HRAM_SIZE],
}

impl Default for HighRam {
    fn default() -> Self {
        HighRam {
            mem: [0u8; HRAM_SIZE],
        }
    }
}

impl HighRam {
    pub fn read(&self, address: usize) -> u8 {
        self.mem[address]
    }
    pub fn write(&mut self, address: usize, byte: u8) {
        self.mem[address] = byte;
    }
}
