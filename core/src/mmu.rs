pub mod memory_map;
pub mod register;

use memory_map::*;
use register::*;

use crate::apu::AudioRegister;
use crate::cartridge::Cartridge;
use crate::interrupt::InterruptRegister;
use crate::joypad::JoypadRegister;
use crate::memory::{BootRom, HighRam, WorkRam};
use crate::ppu::{SpriteAttributeTable, VideoRam, VideoRegister};
use crate::serial::SerialRegister;
use crate::timer::TimerRegister;

#[derive(Default)]
pub struct Mmu {
    boot_rom: BootRom,

    pub vram: VideoRam,
    pub wram: WorkRam,
    pub oam: SpriteAttributeTable,
    pub hram: HighRam,

    pub joypad: JoypadRegister,
    pub serial: SerialRegister,
    pub timer: TimerRegister,
    pub interrupt: InterruptRegister,
    pub audio: AudioRegister,
    pub video: VideoRegister,

    pub cartridge: Option<Cartridge>,
}

impl Mmu {
    fn translate_address(address: u16, base: u16) -> usize {
        (address - base) as usize
    }

    pub fn read(&self, address: u16) -> u8 {
        match address {
            ROM_00_START..=ROM_00_END => self.read_rom_00(address),
            ROM_NN_START..=ROM_NN_END => self.read_rom_nn(address),
            VRAM_START..=VRAM_END => self.read_vram(address),
            EXT_RAM_START..=EXT_RAM_END => self.read_external_ram(address),
            WRAM_0_START..=WRAM_0_END => self.read_wram_0(address),
            WRAM_N_START..=WRAM_N_END => self.read_wram_n(address),
            ECHO_RAM_START..=ECHO_RAM_END => self.read_echo_ram(address),
            OAM_START..=OAM_END => self.read_oam(address),
            UNUSABLE_START..=UNUSABLE_END => panic!("attempted to read from unusuable memory"),
            IO_START..=IO_END => self.read_io(address),
            HRAM_START..=HRAM_END => self.read_hram(address),
            IE_START..=IE_END => self.read_ie(address),
        }
    }
    pub fn write(&mut self, address: u16, byte: u8) {
        // TODO: potential timing problems: changes to memory should be applied at the end of the step
        match address {
            ROM_00_START..=ROM_00_END => panic!("attempted to write to read-only memory"),
            ROM_NN_START..=ROM_NN_END => panic!("attempted to write to read-only memory"),
            VRAM_START..=VRAM_END => self.write_vram(address, byte),
            EXT_RAM_START..=EXT_RAM_END => self.write_external_ram(address, byte),
            WRAM_0_START..=WRAM_0_END => self.write_wram_0(address, byte),
            WRAM_N_START..=WRAM_N_END => self.write_wram_n(address, byte),
            ECHO_RAM_START..=ECHO_RAM_END => panic!("attempted to write to read-only memory"),
            OAM_START..=OAM_END => self.write_oam(address, byte),
            UNUSABLE_START..=UNUSABLE_END => panic!("attempted to write to unusuable memory"),
            IO_START..=IO_END => self.write_io(address, byte),
            HRAM_START..=HRAM_END => self.write_hram(address, byte),
            IE_START..=IE_END => self.write_ie(address, byte),
        }
    }

    fn read_io(&self, address: u16) -> u8 {
        match address {
            REGISTER_JOYP => self.joypad.joyp.read(),
            REGISTER_SB => self.serial.sb.read(),
            REGISTER_SC => self.serial.sc.read(),
            REGISTER_DIV => self.timer.div.read(),
            REGISTER_TIMA => self.timer.tima.read(),
            REGISTER_TMA => self.timer.tma.read(),
            REGISTER_TAC => self.timer.tac.read(),
            REGISTER_IF => self.interrupt.r#if.read(),
            REGISTER_NR10 => self.audio.ch1.nr10.read(),
            REGISTER_NR11 => self.audio.ch1.nr11.read(),
            REGISTER_NR12 => self.audio.ch1.nr12.read(),
            REGISTER_NR13 => self.audio.ch1.nr13.read(),
            REGISTER_NR14 => self.audio.ch1.nr14.read(),
            REGISTER_NR21 => self.audio.ch2.nr21.read(),
            REGISTER_NR22 => self.audio.ch2.nr22.read(),
            REGISTER_NR23 => self.audio.ch2.nr23.read(),
            REGISTER_NR24 => self.audio.ch2.nr24.read(),
            REGISTER_NR30 => self.audio.ch3.nr30.read(),
            REGISTER_NR31 => self.audio.ch3.nr31.read(),
            REGISTER_NR32 => self.audio.ch3.nr32.read(),
            REGISTER_NR33 => self.audio.ch3.nr33.read(),
            REGISTER_NR34 => self.audio.ch3.nr34.read(),
            REGISTER_NR41 => self.audio.ch4.nr41.read(),
            REGISTER_NR42 => self.audio.ch4.nr42.read(),
            REGISTER_NR43 => self.audio.ch4.nr43.read(),
            REGISTER_NR44 => self.audio.ch4.nr44.read(),
            REGISTER_NR50 => self.audio.ctrl.nr50.read(),
            REGISTER_NR51 => self.audio.ctrl.nr51.read(),
            REGISTER_NR52 => self.audio.ctrl.nr52.read(),
            REGISTER_LCDC => self.video.lcdc.read(),
            REGISTER_STAT => self.video.stat.read(),
            REGISTER_SCY => self.video.scy.read(),
            REGISTER_SCX => self.video.scx.read(),
            REGISTER_LY => self.video.ly.read(),
            REGISTER_LYC => self.video.lyc.read(),
            REGISTER_DMA => self.video.dma.read(),
            REGISTER_BGP => self.video.bgp.read(),
            REGISTER_OBP0 => self.video.obp0.read(),
            REGISTER_OBP1 => self.video.obp1.read(),
            REGISTER_WY => self.video.wy.read(),
            REGISTER_WX => self.video.wx.read(),

            AUDIO_WAVE_PATTERN_RAM_START..=AUDIO_WAVE_PATTERN_RAM_END => {
                let address = Self::translate_address(address, AUDIO_WAVE_PATTERN_RAM_START);
                self.audio.ch3.ram.read(address)
            }
            _ => panic!("Attempted to read unknown IO register: {:04X}", address),
        }
    }
    fn write_io(&mut self, address: u16, byte: u8) {
        match address {
            REGISTER_JOYP => self.joypad.joyp.write(byte),
            REGISTER_SB => self.serial.sb.write(byte),
            REGISTER_SC => self.serial.sc.write(byte),
            REGISTER_DIV => self.timer.div.write(byte),
            REGISTER_TIMA => self.timer.tima.write(byte),
            REGISTER_TMA => self.timer.tma.write(byte),
            REGISTER_TAC => self.timer.tac.write(byte),
            REGISTER_IF => self.interrupt.r#if.write(byte),
            REGISTER_NR10 => self.audio.ch1.nr10.write(byte),
            REGISTER_NR11 => self.audio.ch1.nr11.write(byte),
            REGISTER_NR12 => self.audio.ch1.nr12.write(byte),
            REGISTER_NR13 => self.audio.ch1.nr13.write(byte),
            REGISTER_NR14 => self.audio.ch1.nr14.write(byte),
            REGISTER_NR21 => self.audio.ch2.nr21.write(byte),
            REGISTER_NR22 => self.audio.ch2.nr22.write(byte),
            REGISTER_NR23 => self.audio.ch2.nr23.write(byte),
            REGISTER_NR24 => self.audio.ch2.nr24.write(byte),
            REGISTER_NR30 => self.audio.ch3.nr30.write(byte),
            REGISTER_NR31 => self.audio.ch3.nr31.write(byte),
            REGISTER_NR32 => self.audio.ch3.nr32.write(byte),
            REGISTER_NR33 => self.audio.ch3.nr33.write(byte),
            REGISTER_NR34 => self.audio.ch3.nr34.write(byte),
            REGISTER_NR41 => self.audio.ch4.nr41.write(byte),
            REGISTER_NR42 => self.audio.ch4.nr42.write(byte),
            REGISTER_NR43 => self.audio.ch4.nr43.write(byte),
            REGISTER_NR44 => self.audio.ch4.nr44.write(byte),
            REGISTER_NR50 => self.audio.ctrl.nr50.write(byte),
            REGISTER_NR51 => self.audio.ctrl.nr51.write(byte),
            REGISTER_NR52 => self.audio.ctrl.nr52.write(byte),
            REGISTER_LCDC => self.video.lcdc.write(byte),
            REGISTER_STAT => self.video.stat.write(byte),
            REGISTER_SCY => self.video.scy.write(byte),
            REGISTER_SCX => self.video.scx.write(byte),
            REGISTER_LY => self.video.ly.write(byte),
            REGISTER_LYC => self.video.lyc.write(byte),
            REGISTER_DMA => self.video.dma.write(byte), // TODO: do dma
            REGISTER_BGP => self.video.bgp.write(byte),
            REGISTER_OBP0 => self.video.obp0.write(byte),
            REGISTER_OBP1 => self.video.obp1.write(byte),
            REGISTER_WY => self.video.wy.write(byte),
            REGISTER_WX => self.video.wx.write(byte),

            AUDIO_WAVE_PATTERN_RAM_START..=AUDIO_WAVE_PATTERN_RAM_END => {
                let address = Self::translate_address(address, AUDIO_WAVE_PATTERN_RAM_START);
                self.audio.ch3.ram.write(address, byte)
            }
            _ => panic!("Attempted to write unknown IO register: {:04X}", address),
        }
    }

    fn read_ie(&self, _: u16) -> u8 {
        self.interrupt.ie.read()
    }
    fn write_ie(&mut self, _: u16, byte: u8) {
        self.interrupt.ie.write(byte)
    }

    fn read_rom_00(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, ROM_00_START);
        if address < 0x100 && self.boot_rom.enabled {
            self.boot_rom.read(address)
        } else if let Some(ref cartridge) = self.cartridge {
            cartridge.read_fixed_rom_bank(address)
        } else {
            0
        }
    }
    fn read_rom_nn(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, ROM_NN_START);
        if let Some(ref cartridge) = self.cartridge {
            cartridge.read_switchable_rom_bank(address)
        } else {
            0
        }
    }
    fn read_vram(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, VRAM_START);
        self.vram.read(address)
    }
    fn read_external_ram(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, EXT_RAM_START);
        if let Some(ref cartridge) = self.cartridge {
            cartridge.read_ram_bank(address)
        } else {
            0
        }
    }
    fn read_wram_0(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, WRAM_0_START);
        self.wram.read_fixed_bank(address)
    }
    fn read_wram_n(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, WRAM_N_START);
        self.wram.read_switchable_bank(address)
    }
    fn read_echo_ram(&self, address: u16) -> u8 {
        self.read(address - ECHO_RAM_START + WRAM_0_START)
    }
    fn read_oam(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, OAM_START);
        self.oam.read(address)
    }
    fn read_hram(&self, address: u16) -> u8 {
        let address = Self::translate_address(address, HRAM_START);
        self.hram.read(address)
    }
    fn write_vram(&mut self, address: u16, byte: u8) {
        let address = Self::translate_address(address, VRAM_START);
        self.vram.write(address, byte)
    }
    fn write_external_ram(&mut self, address: u16, byte: u8) {
        let address = Self::translate_address(address, EXT_RAM_START);
        self.cartridge
            .as_mut()
            .expect("attempted to write to external memory without cartridge")
            .write_ram_bank(address, byte)
    }
    fn write_wram_0(&mut self, address: u16, byte: u8) {
        let address = Self::translate_address(address, WRAM_0_START);
        self.wram.write_fixed_bank(address, byte)
    }
    fn write_wram_n(&mut self, address: u16, byte: u8) {
        let address = Self::translate_address(address, WRAM_N_START);
        self.wram.write_switchable_bank(address, byte)
    }
    fn write_oam(&mut self, address: u16, byte: u8) {
        let address = Self::translate_address(address, OAM_START);
        self.oam.write(address, byte)
    }
    fn write_hram(&mut self, address: u16, byte: u8) {
        let address = Self::translate_address(address, HRAM_START);
        self.hram.write(address, byte)
    }
}
