#[allow(unused)]
pub mod memory_map {
    pub const ROM_00_START: u16 = 0x0000;
    pub const ROM_00_END: u16 = 0x3FFF;
    pub const ROM_00_SIZE: usize = (ROM_00_END - ROM_00_START + 1) as usize;

    pub const ROM_NN_START: u16 = 0x4000;
    pub const ROM_NN_END: u16 = 0x7FFF;
    pub const ROM_NN_SIZE: usize = (ROM_NN_END - ROM_NN_START + 1) as usize;

    pub const VRAM_START: u16 = 0x8000;
    pub const VRAM_END: u16 = 0x9FFF;
    pub const VRAM_SIZE: usize = (VRAM_END - VRAM_START + 1) as usize;

    pub const EXT_RAM_START: u16 = 0xA000;
    pub const EXT_RAM_END: u16 = 0xBFFF;
    pub const EXT_RAM_SIZE: usize = (EXT_RAM_END - EXT_RAM_START + 1) as usize;

    pub const WRAM_0_START: u16 = 0xC000;
    pub const WRAM_0_END: u16 = 0xCFFF;
    pub const WRAM_0_SIZE: usize = (WRAM_0_END - WRAM_0_START + 1) as usize;

    pub const WRAM_N_START: u16 = 0xD000;
    pub const WRAM_N_END: u16 = 0xDFFF;
    pub const WRAM_N_SIZE: usize = (WRAM_N_END - WRAM_N_START + 1) as usize;

    pub const ECHO_RAM_START: u16 = 0xE000;
    pub const ECHO_RAM_END: u16 = 0xFDFF;
    pub const ECHO_RAM_SIZE: usize = (ECHO_RAM_END - ECHO_RAM_START + 1) as usize;

    pub const OAM_START: u16 = 0xFE00;
    pub const OAM_END: u16 = 0xFE9F;
    pub const OAM_SIZE: usize = (OAM_END - OAM_START + 1) as usize;

    pub const UNUSABLE_START: u16 = 0xFEA0;
    pub const UNUSABLE_END: u16 = 0xFEFF;
    pub const UNUSABLE_SIZE: usize = (UNUSABLE_END - UNUSABLE_START + 1) as usize;

    pub const IO_START: u16 = 0xFF00;
    pub const IO_END: u16 = 0xFF7F;
    pub const IO_SIZE: usize = (IO_END - IO_START + 1) as usize;

    pub const HRAM_START: u16 = 0xFF80;
    pub const HRAM_END: u16 = 0xFFFE;
    pub const HRAM_SIZE: usize = (HRAM_END - HRAM_START + 1) as usize;

    pub const IE_START: u16 = 0xFFFF;
    pub const IE_END: u16 = 0xFFFF;
    pub const IE_SIZE: usize = (IE_END - IE_START + 1) as usize;
}

use crate::cartridge::Cartridge;
use crate::interrupt::InterruptEnableRegister;
use crate::io::Io;
use crate::memory::{HighRam, InternalRom, WorkRam};
use crate::ppu::{ObjectAttributeMemory, VideoRam};
use memory_map::*;

#[derive(Default)]
pub struct MemoryBus {
    pub(crate) wram: WorkRam,
    pub(crate) hram: HighRam,
    pub(crate) vram: VideoRam,
    pub(crate) oam: ObjectAttributeMemory,
    pub(crate) io: Io,
    pub(crate) ie: InterruptEnableRegister,
    pub(crate) cartridge: Option<Cartridge>,
    pub(crate) boot_rom: Option<InternalRom>,
}

impl MemoryBus {
    pub fn load_boot_rom<R: std::io::Read>(&mut self, rom: R) -> std::io::Result<()> {
        let mut boot_rom = InternalRom::default();
        boot_rom.load(rom)?;
        self.boot_rom = Some(boot_rom);
        Ok(())
    }
    
    pub fn read_byte(&self, address: u16) -> u8 {
        unsafe {
            match address {
                ROM_00_START..=ROM_00_END => {
                    if address < 0x0100 {
                        if let Some(boot_rom) = &self.boot_rom {
                            boot_rom.read_byte(address)
                        } else {
                            // TODO
                            0
                        }
                    } else {
                        if let Some(cartridge) = &self.cartridge {
                            cartridge.read_byte(address)
                        } else {
                            // TODO
                            0
                        }
                    }
                }
                ROM_NN_START..=ROM_NN_END => todo!(),
                VRAM_START..=VRAM_END => self.vram.read_byte(address),
                EXT_RAM_START..=EXT_RAM_END => todo!(),
                WRAM_0_START..=WRAM_0_END => self.wram.read_byte(address),
                WRAM_N_START..=WRAM_N_END => self.wram.read_byte(address),
                ECHO_RAM_START..=ECHO_RAM_END => self.wram.read_byte(address),
                OAM_START..=OAM_END => self.oam.read_byte(address),
                UNUSABLE_START..=UNUSABLE_END => 0,
                IO_START..=IO_END => self.io.read_byte(address),
                HRAM_START..=HRAM_END => self.hram.read_byte(address),
                IE_START..=IE_END => self.ie.read_byte(address),
            }
        }
    }
    pub fn write_byte(&mut self, address: u16, byte: u8) {
        unsafe {
            match address {
                ROM_00_START..=ROM_00_END => {
                    if address < 0x0100 {
                        if let Some(boot_rom) = &mut self.boot_rom {
                            boot_rom.write_byte(address, byte)
                        } else {
                            // TODO
                        }
                    } else {
                        if let Some(cartridge) = &mut self.cartridge {
                            cartridge.write_byte(address, byte)
                        } else {
                            // TODO
                        }
                    }
                }
                ROM_NN_START..=ROM_NN_END => todo!(),
                VRAM_START..=VRAM_END => self.vram.write_byte(address, byte),
                EXT_RAM_START..=EXT_RAM_END => todo!(),
                WRAM_0_START..=WRAM_0_END => self.wram.write_byte(address, byte),
                WRAM_N_START..=WRAM_N_END => self.wram.write_byte(address, byte),
                ECHO_RAM_START..=ECHO_RAM_END => self.wram.write_byte(address, byte),
                OAM_START..=OAM_END => self.oam.write_byte(address, byte),
                UNUSABLE_START..=UNUSABLE_END => (),
                IO_START..=IO_END => self.write_io_byte(address, byte),
                HRAM_START..=HRAM_END => self.hram.write_byte(address, byte),
                IE_START..=IE_END => self.ie.write_byte(address, byte),
            }
        }
    }

    unsafe fn write_io_byte(&mut self, address: u16, byte: u8) {
        self.io.write_byte(address, byte)
    }

    //pub fn read_byte_pair(&self, address: u16) -> u16 {
    //    
    //    unimplemented!()
    //}
    //pub fn write_byte_pair(&self, _address: u16, _val: u16) {
    //    unimplemented!()
    //}
}
