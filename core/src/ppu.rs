use crate::io::video::{Mode, Palette, Registers};
use crate::mmu::memory_map::*;
use crate::mmu::MemoryBus;
use rand::prelude::*;

use crate::FRAME_BUFFER_SIZE;

const VRAM_TILE_DATA_START: u16 = 0x8000;
const VRAM_TILE_DATA_END: u16 = 0x97FF;
const VRAM_TILE_DATA_SIZE: usize = (VRAM_TILE_DATA_END - VRAM_TILE_DATA_START + 1) as usize;

const VRAM_BG_MAP_0_START: u16 = 0x9800;
const VRAM_BG_MAP_0_END: u16 = 0x9BFF;
const VRAM_BG_MAP_1_START: u16 = 0x9C00;
const VRAM_BG_MAP_1_END: u16 = 0x9FFF;
const VRAM_BG_MAP_SIZE: usize = (VRAM_BG_MAP_0_END - VRAM_BG_MAP_0_START + 1) as usize;

static_assertions::const_assert_eq!(
    VRAM_BG_MAP_0_END - VRAM_BG_MAP_0_START,
    VRAM_BG_MAP_1_END - VRAM_BG_MAP_1_START
);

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
            VRAM_TILE_DATA_START..=VRAM_TILE_DATA_END => {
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
            VRAM_TILE_DATA_START..=VRAM_TILE_DATA_END => {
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
    backgound_fifo: PixelFifo,
    oam_fifo: PixelFifo,

    frame_buffer: Box<[u8; FRAME_BUFFER_SIZE]>,
}

impl Default for Ppu {
    fn default() -> Self {
        const OFF: u8 = crate::FRAME_BUFFER_PIXEL_OFF;

        Ppu {
            scanline: 0,
            dots: 0,
            backgound_fifo: PixelFifo::default(),
            oam_fifo: PixelFifo::default(),
            frame_buffer: Box::new([OFF; FRAME_BUFFER_SIZE]),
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
            interrupts: &mut bus.io.interrupt,
        };
        executer.step(dots)
    }
}

pub struct PpuExecuter<'a> {
    ppu: &'a mut Ppu,
    registers: &'a mut Registers,
    vram: &'a mut VideoRam,
    oam: &'a mut ObjectAttributeMemory,
    interrupts: &'a mut crate::io::interrupt::Interrupt,
}

impl<'a> PpuExecuter<'a> {
    pub fn step(&mut self, mut dots: usize) -> crate::EmuEvent {
        // 154 scanlines
        // 1 scanline = 456 dots
        //      scanline 0-143
        //              80 dots (scan oam) + 168-291 dots (generate picture) + 85-208 dots (h-blank)
        //      scanline 144-153
        //              456 dots (v-blank)

        //if !self.registers.lcd_display_enable() {
        //    return crate::EmuEvent::None;
        //}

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

            self.interrupts.trigger_hblank();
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

            self.draw_scanline();
            self.interrupts.reset_hblank();
            self.ppu.scanline += 1;
            self.registers.ly = self.ppu.scanline as u8;
            if self.registers.check_coincidence() {
                // TODO: coincidence interrupt
            }
            if self.ppu.scanline < 144 {
                self.registers.set_mode(Mode::OamSearch);
            } else {
                self.interrupts.trigger_vblank();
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
                self.interrupts.reset_vblank();
                self.ppu.scanline = 0;
                self.registers.ly = self.ppu.scanline as u8;
                if self.registers.check_coincidence() {
                    // TODO: coincidence interrupt
                }
                self.registers.set_mode(Mode::OamSearch);
            } else {
                self.ppu.scanline += 1;
                self.registers.set_mode(Mode::VBlank);
            }
        } else {
            self.ppu.dots += *dots;
            *dots = 0;
        }
    }

    fn draw_scanline(&mut self) {
        assert!(
            !self.registers.window_display_enable(),
            "windows rendering not implemented"
        );
        assert!(
            !self.registers.obj_display_enable(),
            "sprite rendering not implemented"
        );

        // TODO: check bg_display
        let bgp_colors = self.registers.get_palette();
        let get_frame_buffer_pixel = |color| {
            let palette = match color {
                Color::Zero => bgp_colors[0],
                Color::One => bgp_colors[1],
                Color::Two => bgp_colors[2],
                Color::Three => bgp_colors[3],
            };
            match palette {
                Palette::White => crate::FRAME_BUFFER_PIXEL_LIGHTEST,
                Palette::LightGray => crate::FRAME_BUFFER_PIXEL_LIGHT,
                Palette::DarkGray => crate::FRAME_BUFFER_PIXEL_DARK,
                Palette::Black => crate::FRAME_BUFFER_PIXEL_DARKEST,
            }
        };

        let tile_map = if self.registers.bg_tile_display_select() {
            &self.vram.bg_map1
        } else {
            &self.vram.bg_map0
        };
        let tile_data = if self.registers.bg_and_window_tile_data_select() {
            &self.vram.tile_data[..0x1000]
        } else {
            &self.vram.tile_data[0x0800..]
        };

        let y = self.ppu.scanline;
        for x in 0..160 {
            let pixel = &mut self.ppu.frame_buffer[y * 160 + x];

            let src_y = y + self.registers.scy as usize;
            let src_x = x + self.registers.scx as usize;

            let tm_y = src_y / 8;
            let tm_x = src_x / 8;
            let tile_index = tile_map[tm_y * 32 + tm_x];

            let tile_pos = tile_index as usize * 16;
            let tile_y = src_y % 8;
            let tile_x = src_x % 8;

            let tile_line = (
                tile_data[tile_pos + (tile_y * 2)],
                tile_data[tile_pos + (tile_y * 2) + 1],
            );
            let bit_mask = 0b_1000_0000 >> tile_x;
            let color = match ((tile_line.1 & bit_mask) != 0, (tile_line.0 & bit_mask) != 0) {
                (false, false) => Color::Zero,
                (false, true) => Color::One,
                (true, false) => Color::Two,
                (true, true) => Color::Three,
            };

            *pixel = get_frame_buffer_pixel(color);
        }
    }
}

#[derive(Clone, Copy)]
enum Color {
    Zero,
    One,
    Two,
    Three,
}

struct Pixel {
    color: Color,
    palette: Palette,
    background_priority: bool,
}
struct PixelFifo {
    pixels: Vec<Pixel>,
}

impl Default for PixelFifo {
    fn default() -> Self {
        let mut pixels = Vec::default();
        pixels.reserve_exact(16);
        PixelFifo { pixels }
    }
}

impl PixelFifo {
    fn push(&mut self, pixel: Pixel) {
        self.pixels.push(pixel)
    }
    fn pop(&mut self) -> Pixel {
        self.pixels.remove(0)
    }
}

type Tile = [[Pixel; 8]; 8];
