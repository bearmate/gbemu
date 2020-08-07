use super::memory;

const VRAM_TILE_DATA_SIZE: usize = 0x17FF;
const VRAM_BG_MAP_SIZE: usize = 0x3FF;
const VRAM_OFFSET: usize = memory::VRAM_START as usize;

/// Collection of video related hardware
///
/// Contains:
/// * vram
/// * oam
/// * video related control and status registers
pub struct Ppu {
    /// video memory: tile data
    tile_data: [u8; VRAM_TILE_DATA_SIZE],

    /// video memory: backround maps
    bg_maps: [[u8; VRAM_BG_MAP_SIZE]; 2],

    /// sprite attribute table (object attribute memory)
    oam: [u8; 0xFFF],

    /// LCD control register
    lcdc: u8,
    /// LCD status register
    stat: u8,

    /// y-scroll register
    scy: u8,
    /// x-scroll register
    scx: u8,

    /// LCD control y-coordinate
    ly: u8,
    /// ly compare register
    lyc: u8,

    /// window y-position register
    wy: u8,
    /// window x-position register
    wx: u8,

    /// DMA transfer register
    dma: u8,

    /// background palette register
    bgp: u8,
    /// object palette 0 register
    obp0: u8,
    /// object palette 1 register
    obp1: u8,
}

enum Mode {
    /// LCD controller is in the H-Blank period and the cpu can access the VRAM and OAM
    HBlank,
    /// LCD controller is in the V-Blank period and the cpu can access the VRAM and OAM
    VBlank,
    /// LCD controller is reading from OAM and the cpu cannot access OAM, but VRAM
    OamSearch,
    /// LCD controller is reading from OAM and VRAM and the cpu cannot access OAM or VRAM
    Transfer,
}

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

fn bit(val: u8, index: u8) -> bool {
    (val & (1 << index)) != 0
}

impl Ppu {
    pub fn lcd_display_enable(&self) -> bool {
        bit(self.lcdc, 7)
    }
    pub fn window_tile_display_select(&self) -> bool {
        bit(self.lcdc, 6)
    }
    pub fn window_display_enable(&self) -> bool {
        bit(self.lcdc, 5)
    }
    pub fn bg_and_window_tile_data_select(&self) -> bool {
        bit(self.lcdc, 4)
    }
    pub fn bg_tile_display_select(&self) -> bool {
        bit(self.lcdc, 3)
    }
    pub fn obj_size_select(&self) -> bool {
        bit(self.lcdc, 2)
    }
    pub fn obj_display_enable(&self) -> bool {
        bit(self.lcdc, 1)
    }
    pub fn bg_display(&self) -> bool {
        bit(self.lcdc, 0)
    }

    pub fn coincidence_interrupt(&self) -> bool {
        bit(self.stat, 6)
    }
    pub fn oam_interrupt(&self) -> bool {
        bit(self.stat, 5)
    }
    pub fn v_blank_interrupt(&self) -> bool {
        bit(self.stat, 4)
    }
    pub fn h_blank_interrupt(&self) -> bool {
        bit(self.stat, 3)
    }
    pub fn coincidence_flag(&self) -> bool {
        bit(self.stat, 2)
    }
    pub fn mode_flag(&self) -> Mode {
        match self.stat & 0b_0000_0011 {
            0 => Mode::HBlank,
            1 => Mode::VBlank,
            2 => Mode::OamSearch,
            3 => Mode::Transfer,
            _ => unreachable!(),
        }
    }

    pub fn write_vram(&mut self, address: usize, byte: u8) {
        match self.mode_flag() {
            Mode::Transfer => {
                // TODO: log warning
                return;
            }
            _ => match address + VRAM_OFFSET {
                0x8000..=0x97FF => self.write_tile_data(address, byte),
                0x9800..=0x9FFF => self.write_bg_maps(address - VRAM_TILE_DATA_SIZE, byte),
                _ => unreachable!(),
            },
        }
    }
    fn write_tile_data(&mut self, address: usize, byte: u8) {
        self.tile_data[address] = byte;
    }
    fn write_bg_maps(&mut self, address: usize, byte: u8) {
        match address + VRAM_OFFSET + VRAM_TILE_DATA_SIZE {
            0x9800..=0x9BFF => self.bg_maps[0][address] = byte,
            0x9C00..=0x9FFF => self.bg_maps[1][address - VRAM_BG_MAP_SIZE] = byte,
            _ => unreachable!(),
        }
    }

    pub fn read_vram(&self, address: usize) -> u8 {
        match self.mode_flag() {
            Mode::Transfer => {
                // TODO: log warning
                0xFF
            }
            _ => match address + VRAM_OFFSET {
                0x8000..=0x97FF => self.read_tile_data(address),
                0x9800..=0x9FFF => self.read_bg_maps(address - VRAM_TILE_DATA_SIZE),
                _ => unreachable!(),
            },
        }
    }
    fn read_tile_data(&self, address: usize) -> u8 {
        self.tile_data[address]
    }
    fn read_bg_maps(&self, address: usize) -> u8 {
        match address + VRAM_OFFSET + VRAM_TILE_DATA_SIZE {
            0x9800..=0x9BFF => self.bg_maps[0][address],
            0x9C00..=0x9FFF => self.bg_maps[1][address - VRAM_BG_MAP_SIZE],
            _ => unreachable!(),
        }
    }

    pub fn write_oam(&mut self, address: usize, byte: u8) {
        match self.mode_flag() {
            Mode::OamSearch | Mode::Transfer => {
                // TODO: log warning
                return;
            }
            _ => {
                self.oam[address] = byte;
            }
        }
    }
    pub fn read_oam(&mut self, address: usize) -> u8 {
        match self.mode_flag() {
            Mode::OamSearch | Mode::Transfer => {
                // TOOD: log warning
                0xFF
            }
            _ => self.oam[address],
        }
    }

    pub fn write_lcdc(&mut self, val: u8) {
        self.lcdc = val;
    }
    pub fn write_stat(&mut self, val: u8) {
        // only bits 6, 5, 4 and 3 are written; 7 is unused; 1 and 2 are read only
        self.stat = (val & 0b_0111_1000) | (self.stat & 0b_0000_0111);
    }
}
