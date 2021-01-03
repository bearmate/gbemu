mod memory;
mod register;

pub use memory::{Sprite, SpriteAttributeTable, VideoRam};
pub use register::VideoRegister;

use crate::interrupt::InterruptRegister;
use crate::mmu::Mmu;

use crate::{
    FRAME_BUFFER_PIXEL_DARK, FRAME_BUFFER_PIXEL_DARKEST, FRAME_BUFFER_PIXEL_LIGHT,
    FRAME_BUFFER_PIXEL_LIGHTEST, FRAME_BUFFER_PIXEL_OFF, FRAME_BUFFER_SIZE,
};

pub enum TileMapSelection {
    /// tile map: 0x9800 - 0x9BFF
    TileMap1,
    /// tile map: 0x9C00 - 0x9FFF
    TileMap2,
}
pub enum TileDataSelection {
    /// tile data: 0x8000 - 0x8FFF
    TileData1,
    /// tile data: 0x8800 - 0x97FF
    TileData2,
}

pub enum SpriteSize {
    Square,
    Portrait,
}

#[derive(Clone, Copy)]
pub enum Palette {
    White,
    LightGray,
    DarkGray,
    Black,
}

#[derive(Clone, Copy)]
pub enum Color {
    Zero,
    One,
    Two,
    Three,
}

pub enum Mode {
    /// LCD controller is in the H-Blank period and the cpu can access the VRAM and OAM
    HBlank,
    /// LCD controller is in the V-Blank period and the cpu can access the VRAM and OAM
    VBlank,
    /// LCD controller is reading from OAM and the cpu cannot access OAM, but VRAM
    OamSearch,
    /// LCD controller is reading from OAM and VRAM and the cpu cannot access OAM or VRAM
    Transfer,
}

pub struct Ppu {
    dots: usize,
    scanned_sprites: Vec<Sprite>,
    frame_buffer: Box<[u8; FRAME_BUFFER_SIZE]>,
}

impl Default for Ppu {
    fn default() -> Self {
        const OFF: u8 = crate::FRAME_BUFFER_PIXEL_OFF;

        Ppu {
            dots: 0,
            scanned_sprites: Vec::with_capacity(10),
            frame_buffer: Box::new([OFF; FRAME_BUFFER_SIZE]),
        }
    }
}

impl Ppu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn frame_buffer_ptr(&self) -> *const u8 {
        self.frame_buffer.as_ptr()
    }

    pub fn execute(&mut self, mmu: &mut Mmu, cycles: u8) {
        let mut executer = PpuExecuter {
            ppu: self,
            registers: &mut mmu.video,
            vram: &mut mmu.vram,
            oam: &mut mmu.oam,
            interrupt: &mut mmu.interrupt,
        };
        // one dots takes the same time as one cycle
        executer.run(cycles as usize)
    }
}

struct PpuExecuter<'a> {
    ppu: &'a mut Ppu,
    registers: &'a mut VideoRegister,
    vram: &'a mut VideoRam,
    oam: &'a mut SpriteAttributeTable,
    interrupt: &'a mut InterruptRegister,
}

impl<'a> PpuExecuter<'a> {
    fn ppu_mode(&self) -> Mode {
        self.registers.stat.mode()
    }
    fn set_ppu_mode(&mut self, mode: Mode) {
        self.registers.stat.set_mode(mode)
        // TODO: check for hblank/vblank interrupts - compare with previous mode!
    }
    fn scanline(&self) -> u8 {
        self.registers.ly.read()
    }
    fn increment_scanline(&mut self) -> Mode {
        let scanline = self.registers.ly.increment();
        // TODO: check for coincidence interrupts
        if scanline < 144 {
            Mode::OamSearch
        } else {
            Mode::VBlank
        }
    }
    fn sprite_tile_data(&self) -> &[u8] {
        self.vram.tile_data_0()
    }
    fn bg_tile_data(&self) -> &[u8] {
        match self.registers.lcdc.bg_tile_data() {
            TileDataSelection::TileData1 => self.vram.tile_data_0(),
            TileDataSelection::TileData2 => self.vram.tile_data_1(),
        }
    }
    fn window_tile_data(&self) -> &[u8] {
        match self.registers.lcdc.window_tile_data() {
            TileDataSelection::TileData1 => self.vram.tile_data_0(),
            TileDataSelection::TileData2 => self.vram.tile_data_1(),
        }
    }
    fn bg_tile_map(&self) -> &[u8] {
        match self.registers.lcdc.bg_tile_map() {
            TileMapSelection::TileMap1 => self.vram.tile_map_0(),
            TileMapSelection::TileMap2 => self.vram.tile_map_1(),
        }
    }
    fn window_tile_map(&self) -> &[u8] {
        match self.registers.lcdc.window_tile_map() {
            TileMapSelection::TileMap1 => self.vram.tile_map_0(),
            TileMapSelection::TileMap2 => self.vram.tile_map_1(),
        }
    }
    fn lcd_enabled(&self) -> bool {
        self.registers.lcdc.lcd_enabled()
    }
    fn sprite_height(&self) -> u8 {
        match self.registers.lcdc.sprite_size() {
            SpriteSize::Portrait => 16,
            SpriteSize::Square => 8,
        }
    }
    fn sprites_enabled(&self) -> bool {
        self.registers.lcdc.sprites_enabled()
    }
    fn bg_enabled(&self) -> bool {
        self.registers.lcdc.background_enabled()
    }
    fn window_enabled(&self) -> bool {
        self.registers.lcdc.window_enabled()
    }
    fn bg_colors(&self) -> [Palette; 4] {
        self.registers.bgp.color_palette()
    }
    fn window_colors(&self) -> [Palette; 4] {
        self.registers.bgp.color_palette()
    }
    fn obj_colors(&self) -> ([Palette; 4], [Palette; 4]) {
        (
            self.registers.obp0.color_palette(),
            self.registers.obp1.color_palette(),
        )
    }
    fn get_pixel_color(
        x: usize,
        y: usize,
        tile_map: &[u8],
        tile_data: &[u8],
        color_palette: &[Palette],
    ) -> Palette {
        // calculate coordinates for indexing the tile map (8 pixel per tile)
        let tm_x = x / 8;
        let tm_y = y / 8;

        // get the tile index from the tile map
        let tile_index = tile_map[tm_y * 32 + tm_x];

        // calculate the correct offsets into the tile
        let tile_pos = tile_index as usize * 16;
        let tile_y = y % 8;
        let tile_x = x % 8;
        let tile_line = (
            tile_data[tile_pos + (tile_y * 2)],
            tile_data[tile_pos + (tile_y * 2) + 1],
        );

        // get color number for the correct pixel
        let bit_mask = 0b_1000_0000 >> tile_x;
        let color = match ((tile_line.1 & bit_mask) != 0, (tile_line.0 & bit_mask) != 0) {
            (false, false) => Color::Zero,
            (false, true) => Color::One,
            (true, false) => Color::Two,
            (true, true) => Color::Three,
        };

        // identify the actual color of the pixel based on the color palette
        match color {
            Color::Zero => color_palette[0],
            Color::One => color_palette[1],
            Color::Two => color_palette[2],
            Color::Three => color_palette[3],
        }
    }

    fn run(&mut self, mut dots: usize) {
        while dots > 0 {
            let next_mode = match self.ppu_mode() {
                Mode::OamSearch => self.run_oam_search(&mut dots),
                Mode::Transfer => self.run_transfer(&mut dots),
                Mode::HBlank => self.run_hblank(&mut dots),
                Mode::VBlank => self.run_vblank(&mut dots),
            };
            self.set_ppu_mode(next_mode);
        }
    }

    fn run_oam_search(&mut self, dots: &mut usize) -> Mode {
        const OAM_DOTS: usize = 80;

        // while oam search the oam is locked and the vram is unlocked
        self.oam.locked = true;
        self.vram.locked = false;

        // calculate the remaining dots for the oam search phase
        let remaining_dots = OAM_DOTS - self.ppu.dots;

        // check if the ppu stays in the oam search phase for this execution
        if remaining_dots > *dots {
            self.ppu.dots += *dots;
            *dots = 0;
            return Mode::OamSearch;
        }

        // scan oam for sprite coordinates that overlap the current line
        self.scan_sprites();

        // finish the oam search phase and change to the transfer phase
        self.ppu.dots = 0;
        *dots -= remaining_dots;
        Mode::Transfer
    }

    fn run_transfer(&mut self, dots: &mut usize) -> Mode {
        // TODO: transfer does take different amount of dots depending on the number of sprites
        const TRANSFER_DOTS: usize = 200;

        // while transfer the oam and vram is locked
        self.oam.locked = true;
        self.vram.locked = true;

        // calculate the remaining dots for the transfer phase
        let remaining_dots = TRANSFER_DOTS - self.ppu.dots;

        // check if the ppu stays in the transfer search phase for this execution
        if remaining_dots > *dots {
            self.ppu.dots += *dots;
            *dots = 0;
            return Mode::Transfer;
        }

        // read oam and vram to generate the line
        self.draw_scanline();

        // finish the transfer phase
        self.ppu.dots = 0;
        *dots -= remaining_dots;
        Mode::HBlank
    }

    fn run_hblank(&mut self, dots: &mut usize) -> Mode {
        // TODO: hblank does take different amount of dots depending of transfer before
        const HBLANK_DOTS: usize = 176;

        // while transfer the oam and vram is unlocked
        self.oam.locked = false;
        self.vram.locked = false;

        // calculate the remaining dots for the transfer phase
        let remaining_dots = HBLANK_DOTS - self.ppu.dots;

        // check if the ppu stays in the transfer search phase for this execution
        if remaining_dots > *dots {
            self.ppu.dots += *dots;
            *dots = 0;
            return Mode::HBlank;
        }

        // blank: do noting

        // finish the hblank phase
        self.ppu.dots = 0;
        *dots -= remaining_dots;
        self.increment_scanline()
    }

    fn run_vblank(&mut self, dots: &mut usize) -> Mode {
        // vblank dots per line - the complete vblank phase lasts for 10 lines: 4560 dots
        const VBLANK_DOTS: usize = 456;

        // while vblank the oam and vram is unlocked
        self.oam.locked = false;
        self.vram.locked = false;

        // calculate the remaining dots for the current line
        let remaining_dots = VBLANK_DOTS - self.ppu.dots;

        // check if the ppu stays on the current line
        if remaining_dots > *dots {
            self.ppu.dots += *dots;
            *dots = 0;
            return Mode::VBlank;
        }

        // blank: do nothing

        // finish the current line
        self.ppu.dots = 0;
        *dots -= remaining_dots;
        self.increment_scanline()
    }

    fn scan_sprites(&mut self) {
        self.ppu.scanned_sprites.clear();

        let scanline = self.scanline();
        let sprite_height = self.sprite_height(); // TODO: is this locked while oam/transfer?

        // TODO: overflowing math !!
        //// scan oam for sprites
        //for sprite in self.oam.sprites() {
        //    // check if sprite intersects with the current scanline
        //    if scanline >= sprite.pos_y - sprite_height && scanline < sprite.pos_y {
        //        self.ppu.scanned_sprites.push(sprite);
        //        // a maximum of 10 sprites per scanline are allowed
        //        if self.ppu.scanned_sprites.len() >= 10 {
        //            break;
        //        }
        //    }
        //}
    }
    fn draw_scanline(&mut self) {
        // get general information
        let scanline = self.scanline();
        let lcd_enabled = self.lcd_enabled();

        // get background information
        let bg_enabled = self.bg_enabled();
        let bg_tile_data = self.bg_tile_data();
        let bg_tile_map = self.bg_tile_map();
        let bg_colors = self.bg_colors();

        // get window information
        let window_enabled = self.window_enabled();
        let window_tile_data = self.window_tile_data();
        let window_tile_map = self.window_tile_map();
        let window_colors = self.window_colors();

        // get sprite information
        let sprites_enabled = self.sprites_enabled();
        let _sprite_tile_data = self.sprite_tile_data();
        let _sprite_colors = self.obj_colors();

        let mut line_buffer = [0u8; 160];

        // calculate pixel colors and write to line buffer
        let y = scanline;
        for x in 0..160 {
            let fb_pixel = &mut line_buffer[x as usize];

            // if lcd is disabled write 'OFF' to the pixel
            if !lcd_enabled {
                *fb_pixel = FRAME_BUFFER_PIXEL_OFF;
                continue;
            }

            // calculate background/window color for the pixel
            let bg_color = if bg_enabled {
                // apply background scrolling to the coordinates
                let x = x as usize + self.registers.scx.read() as usize;
                let y = y as usize + self.registers.scy.read() as usize;

                // get pixel color
                Self::get_pixel_color(x, y, bg_tile_map, bg_tile_data, &bg_colors)
            } else {
                // backgound is disabled - default color is 'white'
                Palette::White
            };

            // calculate window color if the pixel belongs to the window
            let window_color = if window_enabled {
                // get window position
                // TODO: overflowing math
                let window_x = self.registers.wx.read() - 7;
                let window_y = self.registers.wy.read();

                // check if the window overlapps with the pixel
                if y >= window_y && x >= window_x {
                    let color = Self::get_pixel_color(
                        x as usize,
                        y as usize,
                        window_tile_map,
                        window_tile_data,
                        &window_colors,
                    );
                    Some(color)
                } else {
                    None
                }
            } else {
                None
            };

            let /*mut*/ color = window_color.unwrap_or(bg_color);

            if sprites_enabled {
                for sprite in &self.ppu.scanned_sprites {
                    // TODO: overflowing math
                    let _sprite_x = sprite.pos_x - 8;
                    let _sprite_y = sprite.pos_y - 16;

                    todo!("Implement sprite rendering");
                }
            }

            *fb_pixel = match color {
                Palette::Black => FRAME_BUFFER_PIXEL_DARKEST,
                Palette::DarkGray => FRAME_BUFFER_PIXEL_DARK,
                Palette::LightGray => FRAME_BUFFER_PIXEL_LIGHT,
                Palette::White => FRAME_BUFFER_PIXEL_LIGHTEST,
            };
        }

        // copy the line into the frame buffer
        let fb_line = &mut self.ppu.frame_buffer[y as usize * 160..];
        for (fb_pixel, lb_pixel) in fb_line.iter_mut().zip(line_buffer.iter()) {
            *fb_pixel = *lb_pixel;
        }
    }
}
