use crate::mmu::memory_map::*;
use rand::prelude::*;
use std::io::prelude::*;

pub struct InternalRom {
    memory: [u8; 256],
    enabled: bool,
}

impl Default for InternalRom {
    fn default() -> Self {
        // provides empty ROM, boot up sequence should be loaded afterwards
        InternalRom {
            memory: [0u8; 256],
            enabled: false,
        }
    }
}

impl InternalRom {
    pub fn load<R: Read>(&mut self, mut img: R) -> std::io::Result<()> {
        img.read_exact(&mut self.memory)?;
        self.enabled = true;
        Ok(())
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        *self.memory.get_unchecked(address as usize)
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        *self.memory.get_unchecked_mut(address as usize) = byte;
    }
}

pub struct WorkRam {
    bank0: [u8; WRAM_0_SIZE],
    bank1: [u8; WRAM_N_SIZE],
}

impl Default for WorkRam {
    fn default() -> Self {
        // fills WRAM with random data
        let mut rng = thread_rng();
        let mut bank0 = [0u8; WRAM_0_SIZE];
        let mut bank1 = [0u8; WRAM_N_SIZE];

        for byte in &mut bank0 {
            *byte = rng.gen();
        }
        for byte in &mut bank1 {
            *byte = rng.gen();
        }

        WorkRam { bank0, bank1 }
    }
}

const ECHO_RAM_OFFSET: u16 = ECHO_RAM_START - WRAM_0_START;

impl WorkRam {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        match address {
            WRAM_0_START..=WRAM_0_END => self.read_bank_0((address - WRAM_0_START) as usize),
            WRAM_N_START..=WRAM_N_END => self.read_bank_n((address - WRAM_N_START) as usize),
            ECHO_RAM_START..=ECHO_RAM_END => self.read_byte(address - ECHO_RAM_OFFSET),
            _ => std::hint::unreachable_unchecked(),
        }
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        match address {
            WRAM_0_START..=WRAM_0_END => self.write_bank_0((address - WRAM_0_START) as usize, byte),
            WRAM_N_START..=WRAM_N_END => self.write_bank_n((address - WRAM_N_START) as usize, byte),
            ECHO_RAM_START..=ECHO_RAM_END => self.write_byte(address - ECHO_RAM_OFFSET, byte),
            _ => std::hint::unreachable_unchecked(),
        }
    }

    unsafe fn read_bank_0(&self, at: usize) -> u8 {
        *self.bank0.get_unchecked(at)
    }
    unsafe fn read_bank_n(&self, at: usize) -> u8 {
        *self.bank1.get_unchecked(at)
    }
    unsafe fn write_bank_0(&mut self, at: usize, byte: u8) {
        *self.bank0.get_unchecked_mut(at) = byte;
    }
    unsafe fn write_bank_n(&mut self, at: usize, byte: u8) {
        *self.bank1.get_unchecked_mut(at) = byte;
    }
}

pub struct HighRam {
    memory: [u8; HRAM_SIZE],
}

impl Default for HighRam {
    fn default() -> Self {
        // fills HRAM with random data
        let mut rng = thread_rng();
        let mut memory = [0u8; HRAM_SIZE];

        for byte in &mut memory {
            *byte = rng.gen();
        }

        HighRam { memory }
    }
}

impl HighRam {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        self.read((address - HRAM_START) as usize)
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        self.write((address - HRAM_START) as usize, byte)
    }

    unsafe fn read(&self, at: usize) -> u8 {
        *self.memory.get_unchecked(at)
    }
    unsafe fn write(&mut self, at: usize, byte: u8) {
        *self.memory.get_unchecked_mut(at) = byte;
    }
}
