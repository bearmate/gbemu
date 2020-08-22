use crate::util::bit;

const VIDEO_REGISTER_LCDC: u16 = 0xFF40;
const VIDEO_REGISTER_STAT: u16 = 0xFF41;
const VIDEO_REGISTER_SCY: u16 = 0xFF42;
const VIDEO_REGISTER_SCX: u16 = 0xFF43;
const VIDEO_REGISTER_LY: u16 = 0xFF44;
const VIDEO_REGISTER_LYC: u16 = 0xFF45;
const VIDEO_REGISTER_DMA: u16 = 0xFF46;
const VIDEO_REGISTER_BGP: u16 = 0xFF47;
const VIDEO_REGISTER_OBP0: u16 = 0xFF48;
const VIDEO_REGISTER_OBP1: u16 = 0xFF49;
const VIDEO_REGISTER_WY: u16 = 0xFF4A;
const VIDEO_REGISTER_WX: u16 = 0xFF4B;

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

#[derive(Default)]
pub struct Registers {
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

impl Registers {
    fn lcd_display_enable(&self) -> bool {
        bit(self.lcdc, 7)
    }
    fn window_tile_display_select(&self) -> bool {
        bit(self.lcdc, 6)
    }
    fn window_display_enable(&self) -> bool {
        bit(self.lcdc, 5)
    }
    fn bg_and_window_tile_data_select(&self) -> bool {
        bit(self.lcdc, 4)
    }
    fn bg_tile_display_select(&self) -> bool {
        bit(self.lcdc, 3)
    }
    fn obj_size_select(&self) -> bool {
        bit(self.lcdc, 2)
    }
    fn obj_display_enable(&self) -> bool {
        bit(self.lcdc, 1)
    }
    fn bg_display(&self) -> bool {
        bit(self.lcdc, 0)
    }
    fn coincidence_interrupt(&self) -> bool {
        bit(self.stat, 6)
    }
    fn oam_interrupt(&self) -> bool {
        bit(self.stat, 5)
    }
    fn v_blank_interrupt(&self) -> bool {
        bit(self.stat, 4)
    }
    fn h_blank_interrupt(&self) -> bool {
        bit(self.stat, 3)
    }
    fn coincidence_flag(&self) -> bool {
        bit(self.stat, 2)
    }

    pub fn mode_flag(&self) -> Mode {
        match self.stat & 0b_0000_0011 {
            0 => Mode::HBlank,
            1 => Mode::VBlank,
            2 => Mode::OamSearch,
            3 => Mode::Transfer,
            _ => unsafe { std::hint::unreachable_unchecked() },
        }
    }
    pub fn set_mode(&mut self, mode: Mode) {
        match mode {
            Mode::HBlank => self.stat = (self.stat & 0b_1111_1100) | 0,
            Mode::VBlank => self.stat = (self.stat & 0b_1111_1100) | 1,
            Mode::OamSearch => self.stat = (self.stat & 0b_1111_1100) | 2,
            Mode::Transfer => self.stat = (self.stat & 0b_1111_1100) | 3,
        }
    }
}

#[derive(Default)]
pub struct Video {
    pub registers: Registers,
}

impl Video {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        todo!("Video has to be implemented")
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        todo!("Video has to be implemented")
    }
}
