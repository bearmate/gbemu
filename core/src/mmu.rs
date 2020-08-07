use crate::apu::Apu;
use crate::cartridge::Cartridge;
use crate::memory::{HRam, WRam};
use crate::ppu::Ppu;

use std::{
    cmp::min,
    io::{Read, Result, Seek, SeekFrom, Write},
};

pub const ROM_0_START: u16 = 0x0000;
pub const ROM_0_END: u16 = 0x3FFF;
pub const ROM_X_START: u16 = 0x4000;
pub const ROM_X_END: u16 = 0x7FFF;
pub const VRAM_START: u16 = 0x8000;
pub const VRAM_END: u16 = 0x9FFF;
pub const RAM_X_START: u16 = 0xA000;
pub const RAM_X_END: u16 = 0xBFFF;
pub const RAM_START: u16 = 0xC000;
pub const RAM_END: u16 = 0xDFFF;
pub const RAM_ECHO_START: u16 = 0xE000;
pub const RAM_ECHO_END: u16 = 0xFDFF;
pub const OAM_START: u16 = 0xFE00;
pub const OAM_END: u16 = 0xFE9F;
pub const UNUSABLE_START: u16 = 0xFEA0;
pub const UNUSABLE_END: u16 = 0xFEFF;
pub const IO_START: u16 = 0xFF00;
pub const IO_END: u16 = 0xFF7F;
pub const HIGH_RAM_START: u16 = 0xFF80;
pub const HIGH_RAM_END: u16 = 0xFFFE;
pub const INTERRUPT_ENABLE_REGISTER: u16 = 0xFFFF;

pub struct MemoryBus<'a> {
    seek_pos: u16,

    cartridge: &'a mut Option<Cartridge>,
    ppu: &'a mut Ppu,
    wram: &'a mut WRam,
}

impl<'a> MemoryBus<'a> {
    pub fn read_byte(&self, address: u16) -> u8 {
        match address {
            ROM_0_START..=ROM_0_END => todo!(),
            ROM_X_START..=ROM_X_END => todo!(),
            VRAM_START..=VRAM_END => todo!(),
            RAM_X_START..=RAM_X_END => todo!(),
            RAM_START..=RAM_END => todo!(),
            RAM_ECHO_START..=RAM_ECHO_END => todo!(),
            OAM_START..=OAM_END => todo!(),
            UNUSABLE_START..=UNUSABLE_END => todo!(),
            IO_START..=IO_END => todo!(),
            HIGH_RAM_START..=HIGH_RAM_END => todo!(),
            INTERRUPT_ENABLE_REGISTER => todo!(),
        }
    }

    pub fn write_byte(&self, address: u16, val: u8) {
        match address {
            ROM_0_START..=ROM_0_END => todo!(),
            ROM_X_START..=ROM_X_END => todo!(),
            VRAM_START..=VRAM_END => todo!(),
            RAM_X_START..=RAM_X_END => todo!(),
            RAM_START..=RAM_END => todo!(),
            RAM_ECHO_START..=RAM_ECHO_END => todo!(),
            OAM_START..=OAM_END => todo!(),
            UNUSABLE_START..=UNUSABLE_END => todo!(),
            IO_START..=IO_END => todo!(),
            HIGH_RAM_START..=HIGH_RAM_END => todo!(),
            INTERRUPT_ENABLE_REGISTER => todo!(),
        }
    }
}

impl<'a> Seek for MemoryBus<'a> {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64> {
        match pos {
            SeekFrom::Start(offset) => self.seek_pos = offset as u16,
            SeekFrom::End(offset) => self.seek_pos = (std::u16::MAX as i64 + 1 + offset) as u16,
            SeekFrom::Current(offset) => self.seek_pos = (self.seek_pos as i64 + offset) as u16,
        }
        Ok(self.seek_pos as u64)
    }
}

impl<'a> Read for MemoryBus<'a> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let begin = self.seek_pos as usize;
        let end = min(std::u16::MAX as usize + 1, begin + buf.len());
        for i in begin..end {
            buf[i] = self.read_byte(i as u16);
        }
        Ok(end - begin)
    }
}

impl<'a> Write for MemoryBus<'a> {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let begin = self.seek_pos as usize;
        let end = min(std::u16::MAX as usize + 1, begin + buf.len());
        for i in begin..end {
            self.write_byte(i as u16, buf[i - begin]);
        }
        Ok(end - begin)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
