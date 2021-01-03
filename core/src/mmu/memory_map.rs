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

pub const WRAM_N_START: u16 = 0xD000;
pub const WRAM_N_END: u16 = 0xDFFF;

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

pub const AUDIO_WAVE_PATTERN_RAM_START: u16 = 0xFF30;
pub const AUDIO_WAVE_PATTERN_RAM_END: u16 = 0xFF3F;
