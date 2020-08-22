use crate::mmu::memory_map::*;
use crate::mmu::MemoryBus;
use crate::io::video::{Registers, Mode};
use rand::prelude::*;

use crate::FRAME_BUFFER_SIZE;

const VRAM_TILE_DATA_START: u16 = 0x8000;
const VRAM_TIlE_DATA_END: u16 = 0x97FF;
const VRAM_TILE_DATA_SIZE: usize = (VRAM_TIlE_DATA_END - VRAM_TILE_DATA_START + 1) as usize;

const VRAM_BG_MAP_0_START: u16 = 0x9800;
const VRAM_BG_MAP_0_END: u16 = 0x9BFF;
const VRAM_BG_MAP_1_START: u16 = 0x9C00;
const VRAM_BG_MAP_1_END: u16 = 0x9FFF;
const VRAM_BG_MAP_SIZE: usize = (VRAM_BG_MAP_0_END - VRAM_BG_MAP_0_START + 1) as usize;

static_assertions::const_assert_eq!(
    VRAM_BG_MAP_0_END - VRAM_BG_MAP_0_START,
    VRAM_BG_MAP_1_END - VRAM_BG_MAP_1_START
);

enum Pixel {
    WhiteOrTransparent,
    LightGray,
    DarkGray,
    Black,
}

enum Color {
    Zero,
    One,
    Two,
    Three,
}

type Tile = [[Pixel; 8]; 8];


pub struct VideoRam {
    tile_data: [u8; VRAM_TILE_DATA_SIZE],
    bg_map0: [u8; VRAM_BG_MAP_SIZE],
    bg_map1: [u8; VRAM_BG_MAP_SIZE],
}

impl Default for VideoRam {
    fn default() -> Self {
        let mut rng = thread_rng();

        let mut tile_data = [0u8; VRAM_TILE_DATA_SIZE];
        let mut bg_map0 = [0u8; VRAM_BG_MAP_SIZE];
        let mut bg_map1 = [0u8; VRAM_BG_MAP_SIZE];

        for byte in &mut tile_data {
            *byte = rng.gen();
        }
        for byte in &mut bg_map0 {
            *byte = rng.gen();
        }
        for byte in &mut bg_map1 {
            *byte = rng.gen();
        }

        VideoRam {
            tile_data,
            bg_map0,
            bg_map1,
        }
    }
}

impl VideoRam {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        match address {
            VRAM_TILE_DATA_START..=VRAM_TIlE_DATA_END => {
                self.read_tile_data((address - VRAM_TILE_DATA_START) as usize)
            }
            VRAM_BG_MAP_0_START..=VRAM_BG_MAP_0_END => {
                self.read_bg_map0((address - VRAM_BG_MAP_0_START) as usize)
            }
            VRAM_BG_MAP_1_START..=VRAM_BG_MAP_1_END => {
                self.read_bg_map1((address - VRAM_BG_MAP_1_START) as usize)
            }
            _ => std::hint::unreachable_unchecked(),
        }
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        match address {
            VRAM_TILE_DATA_START..=VRAM_TIlE_DATA_END => {
                self.write_tile_data((address - VRAM_TILE_DATA_START) as usize, byte)
            }
            VRAM_BG_MAP_0_START..=VRAM_BG_MAP_0_END => {
                self.write_bg_map0((address - VRAM_BG_MAP_0_START) as usize, byte)
            }
            VRAM_BG_MAP_1_START..=VRAM_BG_MAP_1_END => {
                self.write_bg_map1((address - VRAM_BG_MAP_1_START) as usize, byte)
            }
            _ => std::hint::unreachable_unchecked(),
        }
    }

    unsafe fn read_tile_data(&self, at: usize) -> u8 {
        *self.tile_data.get_unchecked(at)
    }
    unsafe fn read_bg_map0(&self, at: usize) -> u8 {
        *self.bg_map0.get_unchecked(at)
    }
    unsafe fn read_bg_map1(&self, at: usize) -> u8 {
        *self.bg_map1.get_unchecked(at)
    }

    unsafe fn write_tile_data(&mut self, at: usize, byte: u8) {
        *self.tile_data.get_unchecked_mut(at) = byte;
    }
    unsafe fn write_bg_map0(&mut self, at: usize, byte: u8) {
        *self.bg_map0.get_unchecked_mut(at) = byte;
    }
    unsafe fn write_bg_map1(&mut self, at: usize, byte: u8) {
        *self.bg_map1.get_unchecked_mut(at) = byte;
    }
}

pub struct ObjectAttributeMemory {
    memory: [u8; OAM_SIZE],
}

impl Default for ObjectAttributeMemory {
    fn default() -> Self {
        let mut rng = thread_rng();
        let mut memory = [0u8; OAM_SIZE];

        for byte in &mut memory {
            *byte = rng.gen();
        }

        ObjectAttributeMemory { memory }
    }
}

impl ObjectAttributeMemory {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        self.read((address - OAM_START) as usize)
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        self.write((address - OAM_START) as usize, byte);
    }

    unsafe fn read(&self, at: usize) -> u8 {
        *self.memory.get_unchecked(at)
    }
    unsafe fn write(&mut self, at: usize, byte: u8) {
        *self.memory.get_unchecked_mut(at) = byte;
    }
}

pub struct Ppu {
    scanline: usize,
    dots: usize,
    frame_finished: bool,
    frame_buffer: Box<[u8; FRAME_BUFFER_SIZE]>,
}

impl Default for Ppu {
    fn default() -> Self {
        const OFF: u8 = crate::FRAME_BUFFER_PIXEL_OFF;

        Ppu {
            frame_buffer: Box::new([OFF; FRAME_BUFFER_SIZE]),
            ..Default::default()
        }
    }
}

impl Ppu {
    pub fn frame_buffer_ptr(&self) -> *const u8 {
        self.frame_buffer.as_ptr()
    }

    pub fn step(&mut self, bus: &mut MemoryBus, dots: usize) -> crate::EmuEvent {
        let mut executer = PpuExecuter {
            ppu: self,
            registers: &mut bus.io.video.registers,
            vram: &mut bus.vram,
            oam: &mut bus.oam,
        };
        executer.step(dots)
    }
}

pub struct PpuExecuter<'a> {
    ppu: &'a mut Ppu,
    registers: &'a mut Registers,
    vram: &'a mut VideoRam,
    oam: &'a mut ObjectAttributeMemory,
}

impl<'a> PpuExecuter<'a> {
    pub fn step(&mut self, mut dots: usize) -> crate::EmuEvent {
        // 154 scanlines
        // 1 scanline = 456 dots
        //      scanline 0-143
        //              80 dots (scan oam) + 168-291 dots (generate picture) + 85-208 dots (h-blank)
        //      scanline 144-153
        //              456 dots (v-blank)

        let scanline = self.ppu.scanline;
        while dots > 0 {
            match self.registers.mode_flag() {
                Mode::OamSearch => self.step_oam_search(&mut dots),
                Mode::Transfer => self.step_transfer(&mut dots),
                Mode::HBlank => self.step_hblank(&mut dots),
                Mode::VBlank => self.step_vblank(&mut dots),
            }
        }

        if self.ppu.scanline < scanline {
            crate::EmuEvent::FrameFinished
        } else {
            crate::EmuEvent::None
        }
    }
    fn step_oam_search(&mut self, dots: &mut usize) {
        const OAM_DOTS: usize = 80;
        let remaining_dots = OAM_DOTS - self.ppu.dots;
        if *dots >= remaining_dots {
            *dots -= remaining_dots;
            self.ppu.dots = 0;

            self.finish_oam_search();
            self.registers.set_mode(Mode::Transfer);
        } else {
            self.ppu.dots += *dots;
            *dots = 0;
        }
    }
    fn step_transfer(&mut self, dots: &mut usize) {
        const TRANSFER_DOTS: usize = 200;
        let remaining_dots = TRANSFER_DOTS - self.ppu.dots;
        if *dots >= remaining_dots {
            *dots -= remaining_dots;
            self.ppu.dots = 0;

            self.finish_transfer();
            self.registers.set_mode(Mode::HBlank);
        } else {
            self.ppu.dots += *dots;
            *dots = 0;
        }
    }
    fn step_hblank(&mut self, dots: &mut usize) {
        const HBLANK_DOTS: usize = 176;
        let remaining_dots = HBLANK_DOTS - self.ppu.dots;
        if *dots >= remaining_dots {
            *dots -= remaining_dots;
            self.ppu.dots = 0;

            self.finish_hblank();
            self.ppu.scanline += 1;
            if self.ppu.scanline < 144 {
                self.registers.set_mode(Mode::OamSearch);
            } else {
                self.registers.set_mode(Mode::VBlank);
            }
        } else {
            self.ppu.dots += *dots;
            *dots = 0;
        }
    }
    fn step_vblank(&mut self, dots: &mut usize) {
        const VBLANK_DOTS: usize = 456;
        let remaining_dots = VBLANK_DOTS - self.ppu.dots;
        if *dots >= remaining_dots {
            *dots -= remaining_dots;
            self.ppu.dots = 0;

            if self.ppu.scanline >= 153 {
                self.finish_vblank();
                self.ppu.scanline = 0;
                self.registers.set_mode(Mode::OamSearch);
            } else {
                self.ppu.scanline += 1;
                self.registers.set_mode(Mode::VBlank);
            }
        }
    }

    fn finish_oam_search(&mut self) {
        todo!()
    }
    fn finish_transfer(&mut self) {
        todo!()
    }
    fn finish_hblank(&mut self) {
        todo!()
    }
    fn finish_vblank(&mut self) {
        todo!()
    }
}
