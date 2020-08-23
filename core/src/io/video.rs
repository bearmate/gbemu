use crate::util::BitOps;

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

#[derive(Clone, Copy)]
pub enum Palette {
    White,
    LightGray,
    DarkGray,
    Black,
}

#[derive(Default)]
pub struct Registers {
    /// LCD control register
    pub lcdc: u8,
    /// LCD status register
    pub stat: u8,

    /// y-scroll register
    pub scy: u8,
    /// x-scroll register
    pub scx: u8,

    /// LCD control y-coordinate
    pub ly: u8,
    /// ly compare register
    pub lyc: u8,

    /// window y-position register
    pub wy: u8,
    /// window x-position register
    pub wx: u8,

    /// DMA transfer register
    pub dma: u8,

    /// background palette register
    pub bgp: u8,
    /// object palette 0 register
    pub obp0: u8,
    /// object palette 1 register
    pub obp1: u8,
}

impl Registers {
    pub fn lcd_display_enable(&self) -> bool {
        self.lcdc.test_bit(7)
    }
    pub fn window_tile_display_select(&self) -> bool {
        self.lcdc.test_bit(6)
    }
    pub fn window_display_enable(&self) -> bool {
        self.lcdc.test_bit(5)
    }
    pub fn bg_and_window_tile_data_select(&self) -> bool {
        self.lcdc.test_bit(4)
    }
    pub fn bg_tile_display_select(&self) -> bool {
        self.lcdc.test_bit(3)
    }
    pub fn obj_size_select(&self) -> bool {
        self.lcdc.test_bit(2)
    }
    pub fn obj_display_enable(&self) -> bool {
        self.lcdc.test_bit(1)
    }
    pub fn bg_display(&self) -> bool {
        self.lcdc.test_bit(0)
    }
    pub fn coincidence_interrupt(&self) -> bool {
        self.stat.test_bit(6)
    }
    pub fn oam_interrupt(&self) -> bool {
        self.stat.test_bit(5)
    }
    pub fn v_blank_interrupt(&self) -> bool {
        self.stat.test_bit(4)
    }
    pub fn h_blank_interrupt(&self) -> bool {
        self.stat.test_bit(3)
    }
    pub fn coincidence_flag(&self) -> bool {
        self.stat.test_bit(2)
    }
    pub fn set_coincidence_flag(&mut self) {
        self.stat.set_bit(2)
    }
    pub fn reset_coincidence_flag(&mut self) {
        self.stat.reset_bit(2)
    }
    pub fn check_coincidence(&mut self) -> bool {
        let coincidence = if self.ly == self.lyc {
            self.set_coincidence_flag();
            true
        }
        else {
            self.reset_coincidence_flag();
            false
        };
        coincidence && self.coincidence_interrupt()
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

    pub fn get_palette(&self) -> [Palette; 4] {
        let get_color = |ms, ls| match (ms, ls) {
            (false, false) => Palette::White,
            (false, true) => Palette::LightGray,
            (true, false) => Palette::DarkGray,
            (true, true) => Palette::Black,
        };

        let color0 = get_color(self.bgp.test_bit(1), self.bgp.test_bit(0));
        let color1 = get_color(self.bgp.test_bit(3), self.bgp.test_bit(2));
        let color2 = get_color(self.bgp.test_bit(5), self.bgp.test_bit(4));
        let color3 = get_color(self.bgp.test_bit(7), self.bgp.test_bit(6));

        [color0, color1, color2, color3]
    }
}

#[derive(Default)]
pub struct Video {
    pub registers: Registers,

    dma: Option<u16>,
    interrupt: bool,
}

const BEFORE_VIDEO: u16 = super::IO_VIDEO_START - 1;
const AFTER_VIDEO: u16 = super::IO_VIDEO_END + 1;

impl Video {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        // TODO: check if something has to be adjusted in some form on read of registers
        match address {
            0x0000..=BEFORE_VIDEO => std::hint::unreachable_unchecked(),
            AFTER_VIDEO..=0xFFFF => std::hint::unreachable_unchecked(),
            VIDEO_REGISTER_LCDC => self.registers.lcdc,
            VIDEO_REGISTER_STAT => self.registers.stat,
            VIDEO_REGISTER_SCY => self.registers.scy,
            VIDEO_REGISTER_SCX => self.registers.scx,
            VIDEO_REGISTER_LY => self.registers.ly,
            VIDEO_REGISTER_LYC => self.registers.lyc,
            VIDEO_REGISTER_DMA => self.registers.dma,
            VIDEO_REGISTER_BGP => self.registers.bgp,
            VIDEO_REGISTER_OBP0 => self.registers.obp0,
            VIDEO_REGISTER_OBP1 => self.registers.obp1,
            VIDEO_REGISTER_WY => self.registers.wy,
            VIDEO_REGISTER_WX => self.registers.wx,
        }
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        match address {
            0x0000..=BEFORE_VIDEO => std::hint::unreachable_unchecked(),
            AFTER_VIDEO..=0xFFFF => std::hint::unreachable_unchecked(),
            VIDEO_REGISTER_LCDC => self.registers.lcdc = byte,
            VIDEO_REGISTER_STAT => {
                self.registers.stat = (self.registers.stat & 0b_0000_0111) | (byte & 0b0111_1000)
            } // TODO: check for changed interrupt mask
            VIDEO_REGISTER_SCY => self.registers.scy = byte,
            VIDEO_REGISTER_SCX => self.registers.scx = byte,
            VIDEO_REGISTER_LY => {
                self.registers.ly = byte;
                self.check_coincidence();
            }
            VIDEO_REGISTER_LYC => {
                self.registers.lyc = byte;
                self.check_coincidence();
            }
            VIDEO_REGISTER_DMA => {
                self.registers.dma = byte;
                self.dma = Some((byte as u16) << 8)
            }
            VIDEO_REGISTER_BGP => self.registers.bgp = byte,
            VIDEO_REGISTER_OBP0 => self.registers.obp0 = byte,
            VIDEO_REGISTER_OBP1 => self.registers.obp1 = byte,
            VIDEO_REGISTER_WY => self.registers.wy = byte,
            VIDEO_REGISTER_WX => self.registers.wx = byte,
        }
    }

    fn check_coincidence(&mut self) {
        if self.registers.check_coincidence() {
            self.interrupt = true;
        }
    }

    pub fn check_dma(&mut self) -> Option<u16> {
        self.dma.take()
    }
    pub fn check_interrupt(&mut self) -> bool {
        std::mem::take(&mut self.interrupt)
    }
}
