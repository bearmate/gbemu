use super::{Mode, Palette, SpriteSize, TileDataSelection, TileMapSelection};
use bitflags::bitflags;

bitflags! {
    #[derive(Default)]
    struct LcdControlFlags: u8 {
        const BG_DISPLAY = 0b_0000_0001;
        const OBJ_DISPLAY_ENABLE = 0b_0000_0010;
        const OBJ_SIZE = 0b_0000_0100;
        const BG_TILE_MAP_DISPLAY_SELECT = 0b_0000_1000;
        const BG_WINDOW_TILE_DATA_SELECT = 0b_0001_0000;
        const WINDOW_DISPLAY_ENABLE = 0b_0010_0000;
        const WINDOW_TILE_MAP_DISPLAY_SELECT = 0b_0100_0000;
        const LCD_DISPLAY_ENABLE = 0b_1000_0000;

        const READ_MASK = 0b_1111_1111; // TODO: are these readable?
        const WRITE_MASK = 0b_1111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct LcdStatusFlags: u8 {
        const MODE_FLAG = 0b_0000_0011;
        const COINCEDENCE_FLAG = 0b_0000_0100;
        const H_BLANK_INTERRUPT = 0b_0000_1000;
        const V_BLANK_INTERRUPT = 0b_0001_0000;
        const OAM_INTERRUPT = 0b_0010_0000;
        const COINCEDENCE_INTERRUPT = 0b_0100_0000;

        const READ_MASK = 0b_0111_1111;
        const WRITE_MASK = 0b_0111_1000;
    }
}

bitflags! {
    #[derive(Default)]
    struct PaletteDataFlags: u8 {
        const COLOR_0 = 0b_0000_0011;
        const COLOR_1 = 0b_0000_1100;
        const COLOR_2 = 0b_0011_0000;
        const COLOR_3 = 0b_1100_0000;

        const READ_MASK = 0b_1111_1111;
        const WRITE_MASK = 0b_1111_1111;
    }
}

macro_rules! declare_video_register {
    ($name:ident, $flags:ty) => {
        #[derive(Default)]
        pub struct $name($flags);

        impl $name {
            pub fn read(&self) -> u8 {
                (self.0 & <$flags>::READ_MASK).bits()
            }
            pub fn write(&mut self, byte: u8) {
                self.0
                    .insert(<$flags>::from_bits_truncate(byte) & <$flags>::WRITE_MASK);
            }
        }
    };
    ($name:ident : r/w) => {
        #[derive(Default)]
        pub struct $name(u8);

        impl $name {
            pub fn read(&self) -> u8 {
                self.0
            }
            pub fn write(&mut self, byte: u8) {
                self.0 = byte
            }
        }
    };
    ($name:ident : r) => {
        #[derive(Default)]
        pub struct $name(u8);

        impl $name {
            pub fn read(&self) -> u8 {
                self.0
            }
            pub fn write(&mut self, _: u8) {}
        }
    };
}

declare_video_register!(LcdControl, LcdControlFlags);
declare_video_register!(LcdStatus, LcdStatusFlags);
declare_video_register!(LcdScrollY: r / w);
declare_video_register!(LcdScrollX: r / w);
declare_video_register!(LcdY: r);
declare_video_register!(LcdYCompare: r / w);
declare_video_register!(WindowY: r / w);
declare_video_register!(WindowX: r / w);
declare_video_register!(DmaTransfer: r / w);
declare_video_register!(BgPaletteData, PaletteDataFlags);
declare_video_register!(ObjectPalette0Data, PaletteDataFlags);
declare_video_register!(ObjectPalette1Data, PaletteDataFlags);

impl LcdControl {
    pub fn lcd_enabled(&self) -> bool {
        self.0.contains(LcdControlFlags::LCD_DISPLAY_ENABLE)
    }
    pub fn window_tile_map(&self) -> TileMapSelection {
        if self
            .0
            .contains(LcdControlFlags::WINDOW_TILE_MAP_DISPLAY_SELECT)
        {
            TileMapSelection::TileMap2
        } else {
            TileMapSelection::TileMap1
        }
    }
    pub fn window_enabled(&self) -> bool {
        self.0.contains(LcdControlFlags::WINDOW_DISPLAY_ENABLE) && self.background_enabled()
    }
    fn bg_window_tile_data(&self) -> TileDataSelection {
        if self.0.contains(LcdControlFlags::BG_TILE_MAP_DISPLAY_SELECT) {
            TileDataSelection::TileData1
        } else {
            TileDataSelection::TileData2
        }
    }
    pub fn bg_tile_data(&self) -> TileDataSelection {
        self.bg_window_tile_data()
    }
    pub fn window_tile_data(&self) -> TileDataSelection {
        self.bg_window_tile_data()
    }
    pub fn bg_tile_map(&self) -> TileMapSelection {
        if self.0.contains(LcdControlFlags::BG_TILE_MAP_DISPLAY_SELECT) {
            TileMapSelection::TileMap2
        } else {
            TileMapSelection::TileMap1
        }
    }
    pub fn sprite_size(&self) -> SpriteSize {
        // TODO: check if it is the other way around
        if self.0.contains(LcdControlFlags::OBJ_SIZE) {
            SpriteSize::Portrait
        } else {
            SpriteSize::Square
        }
    }
    pub fn sprites_enabled(&self) -> bool {
        self.0.contains(LcdControlFlags::OBJ_DISPLAY_ENABLE)
    }
    pub fn background_enabled(&self) -> bool {
        self.0.contains(LcdControlFlags::BG_DISPLAY)
    }
}

impl LcdStatus {
    pub fn coincidence_interrupt_enabled(&self) -> bool {
        self.0.contains(LcdStatusFlags::COINCEDENCE_INTERRUPT)
    }
    pub fn oam_interrupt_enabled(&self) -> bool {
        self.0.contains(LcdStatusFlags::OAM_INTERRUPT)
    }
    pub fn v_blank_interrupt_enabled(&self) -> bool {
        self.0.contains(LcdStatusFlags::V_BLANK_INTERRUPT)
    }
    pub fn h_blank_interrupt_enabled(&self) -> bool {
        self.0.contains(LcdStatusFlags::H_BLANK_INTERRUPT)
    }
    pub fn mode(&self) -> Mode {
        let bits = (self.0 & LcdStatusFlags::MODE_FLAG).bits();
        match (bits & 0b10 != 0, bits & 0b01 != 0) {
            (false, false) => Mode::HBlank,
            (false, true) => Mode::VBlank,
            (true, false) => Mode::OamSearch,
            (true, true) => Mode::Transfer,
        }
    }
    pub fn set_mode(&mut self, mode: Mode) {
        let bits = match mode {
            Mode::HBlank => 0b_00,
            Mode::VBlank => 0b_01,
            Mode::OamSearch => 0b_10,
            Mode::Transfer => 0b_11,
        };
        self.0.remove(LcdStatusFlags::MODE_FLAG);
        self.0.insert(LcdStatusFlags::from_bits_truncate(bits));
    }
}

impl LcdY {
    pub fn increment(&mut self) -> u8 {
        self.0 += 1;
        self.0 %= 154;
        self.0
    }
}

macro_rules! impl_color_palette {
    ($type:ty) => {
        impl $type {
            fn color(&self, shift: u8) -> Palette {
                let c = self.0.bits() >> shift;
                match (c & 0b10 != 0, c & 0b01 != 0) {
                    (false, false) => Palette::White,
                    (false, true) => Palette::LightGray,
                    (true, false) => Palette::DarkGray,
                    (true, true) => Palette::Black,
                }
            }
            pub fn color_palette(&self) -> [Palette; 4] {
                [self.color(0), self.color(2), self.color(4), self.color(6)]
            }
        }
    };
}

impl_color_palette!(BgPaletteData);
impl_color_palette!(ObjectPalette0Data);
impl_color_palette!(ObjectPalette1Data);

#[derive(Default)]
pub struct VideoRegister {
    /// LCD control register
    pub lcdc: LcdControl,
    /// LCD status register
    pub stat: LcdStatus,

    /// y-scroll register
    pub scy: LcdScrollY,
    /// x-scroll register
    pub scx: LcdScrollX,

    /// LCD control y-coordinate
    pub ly: LcdY,
    /// ly compare register
    pub lyc: LcdYCompare,

    /// window y-position register
    pub wy: WindowY,
    /// window x-position register
    pub wx: WindowX,

    /// DMA transfer register
    pub dma: DmaTransfer,

    /// background palette register
    pub bgp: BgPaletteData,
    /// object palette 0 register
    pub obp0: ObjectPalette0Data,
    /// object palette 1 register
    pub obp1: ObjectPalette1Data,
}
