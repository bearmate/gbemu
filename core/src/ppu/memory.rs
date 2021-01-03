use bitflags::bitflags;

use super::{Color, Mode, SpriteSize};
use crate::mmu::memory_map::*;

const VRAM_TILE_DATA_0_START: u16 = 0x8000;
const VRAM_TILE_DATA_0_END: u16 = 0x8FFF;
const VRAM_TILE_DATA_1_START: u16 = 0x8800;
const VRAM_TILE_DATA_1_END: u16 = 0x97FF;
const VRAM_TILE_DATA_START: u16 = VRAM_TILE_DATA_0_START;
const VRAM_TILE_DATA_END: u16 = VRAM_TILE_DATA_1_END;
const VRAM_TILE_DATA_0_SIZE: usize = (VRAM_TILE_DATA_0_END - VRAM_TILE_DATA_0_START + 1) as usize;
const VRAM_TILE_DATA_1_SIZE: usize = (VRAM_TILE_DATA_1_END - VRAM_TILE_DATA_1_START + 1) as usize;
const VRAM_TILE_DATA_SIZE: usize = (VRAM_TILE_DATA_END - VRAM_TILE_DATA_START + 1) as usize;

const VRAM_BG_MAP_0_START: u16 = 0x9800;
const VRAM_BG_MAP_0_END: u16 = 0x9BFF;
const VRAM_BG_MAP_0_SIZE: usize = (VRAM_BG_MAP_0_END - VRAM_BG_MAP_0_START + 1) as usize;
const VRAM_BG_MAP_1_START: u16 = 0x9C00;
const VRAM_BG_MAP_1_END: u16 = 0x9FFF;
const VRAM_BG_MAP_1_SIZE: usize = (VRAM_BG_MAP_1_END - VRAM_BG_MAP_1_START + 1) as usize;

const VRAM_TILE_DATA_0_OFFSET: usize = (VRAM_TILE_DATA_0_START - VRAM_START) as usize;
const VRAM_TILE_DATA_1_OFFSET: usize = (VRAM_TILE_DATA_1_START - VRAM_START) as usize;
const VRAM_BG_MAP_0_OFFSET: usize = (VRAM_BG_MAP_0_START - VRAM_START) as usize;
const VRAM_BG_MAP_1_OFFSET: usize = (VRAM_BG_MAP_1_START - VRAM_START) as usize;

static_assertions::const_assert_eq!(VRAM_BG_MAP_0_SIZE, VRAM_BG_MAP_1_SIZE);
static_assertions::const_assert_eq!(
    VRAM_SIZE,
    VRAM_TILE_DATA_SIZE + VRAM_BG_MAP_0_SIZE + VRAM_BG_MAP_1_SIZE,
);

pub struct VideoRam {
    mem: [u8; VRAM_SIZE],
    pub locked: bool,
}

impl Default for VideoRam {
    fn default() -> Self {
        VideoRam {
            mem: [0u8; VRAM_SIZE],
            locked: false, // TODO: start with true or false? atm: false for OAM search period
        }
    }
}

impl VideoRam {
    pub fn tile_data_0(&self) -> &[u8] {
        &self.mem[VRAM_TILE_DATA_0_OFFSET..VRAM_TILE_DATA_0_OFFSET + VRAM_TILE_DATA_0_SIZE]
    }
    pub fn tile_data_0_mut(&mut self) -> &mut [u8] {
        &mut self.mem[VRAM_TILE_DATA_0_OFFSET..VRAM_TILE_DATA_0_OFFSET + VRAM_TILE_DATA_0_SIZE]
    }
    pub fn tile_data_1(&self) -> &[u8] {
        &self.mem[VRAM_TILE_DATA_1_OFFSET..VRAM_TILE_DATA_1_OFFSET + VRAM_TILE_DATA_1_SIZE]
    }
    pub fn tile_data_1_mut(&mut self) -> &mut [u8] {
        &mut self.mem[VRAM_TILE_DATA_1_OFFSET..VRAM_TILE_DATA_1_OFFSET + VRAM_TILE_DATA_1_SIZE]
    }
    pub fn tile_map_0(&self) -> &[u8] {
        &self.mem[VRAM_BG_MAP_0_OFFSET..VRAM_BG_MAP_0_OFFSET + VRAM_BG_MAP_0_SIZE]
    }
    pub fn tile_map_0_mut(&mut self) -> &mut [u8] {
        &mut self.mem[VRAM_BG_MAP_0_OFFSET..VRAM_BG_MAP_0_OFFSET + VRAM_BG_MAP_0_SIZE]
    }
    pub fn tile_map_1(&self) -> &[u8] {
        &self.mem[VRAM_BG_MAP_1_OFFSET..VRAM_BG_MAP_1_OFFSET + VRAM_BG_MAP_1_SIZE]
    }
    pub fn tile_map_1_mut(&mut self) -> &mut [u8] {
        &mut self.mem[VRAM_BG_MAP_1_OFFSET..VRAM_BG_MAP_1_OFFSET + VRAM_BG_MAP_1_SIZE]
    }

    pub fn read(&self, address: usize) -> u8 {
        if self.locked {
            0xFF
        } else {
            self.mem[address]
        }
    }
    pub fn write(&mut self, address: usize, byte: u8) {
        if !self.locked {
            self.mem[address] = byte;
        }
    }
}

pub struct SpriteAttributeTable {
    mem: [u8; OAM_SIZE],
    pub locked: bool,
}

pub struct SpriteIter<'a, I: Iterator<Item = &'a [u8]>> {
    oam: I,
}

impl Default for SpriteAttributeTable {
    fn default() -> Self {
        SpriteAttributeTable {
            mem: [0u8; OAM_SIZE],
            locked: false, // TODO: start with true or false? atm: true for OAM search period
        }
    }
}

impl SpriteAttributeTable {
    pub fn read(&self, address: usize) -> u8 {
        if self.locked {
            0xFF
        } else {
            self.mem[address]
        }
    }
    pub fn write(&mut self, address: usize, byte: u8) {
        if !self.locked {
            self.mem[address] = byte;
        }
    }
    pub fn sprites(&self) -> SpriteIter<std::slice::Chunks<u8>> {
        SpriteIter {
            oam: self.mem.chunks(4),
        }
    }
}

impl<'a, I: Iterator<Item = &'a [u8]>> std::iter::Iterator for SpriteIter<'a, I> {
    type Item = Sprite;

    fn next(&mut self) -> Option<Self::Item> {
        let sprite = self.oam.next()?;
        Some(sprite.into())
    }
}

pub struct Tile<'a> {
    mem: &'a [u8],
}

pub struct TileLine<'a> {
    mem: &'a [u8],
}

pub struct Pixel {
    color: Color,
}

bitflags! {
    struct SpriteAttributes: u8 {
        const PALETTE_NUMBER = 0b_0001_0000;
        const X_FLIP = 0b_0010_0000;
        const Y_FLIP = 0b_0100_0000;
        const PRIORITY = 0b_1000_0000;
    }
}

pub struct Sprite {
    pub pos_y: u8,
    pub pos_x: u8,
    pub tile_number: u8,
    attributes: SpriteAttributes,
}

impl From<&[u8]> for Sprite {
    fn from(memory: &[u8]) -> Self {
        Sprite {
            pos_y: memory[0],
            pos_x: memory[1],
            tile_number: memory[2],
            attributes: SpriteAttributes::from_bits_truncate(memory[3]),
        }
    }
}

impl Sprite {
    pub fn alternative_colors(&self) -> bool {
        self.attributes.contains(SpriteAttributes::PALETTE_NUMBER)
    }
    pub fn x_flip(&self) -> bool {
        self.attributes.contains(SpriteAttributes::X_FLIP)
    }
    pub fn y_flip(&self) -> bool {
        self.attributes.contains(SpriteAttributes::Y_FLIP)
    }
    pub fn bg_has_prio(&self) -> bool {
        self.attributes.contains(SpriteAttributes::PRIORITY)
    }
}
