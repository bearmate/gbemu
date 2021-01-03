// joypad register
pub const REGISTER_JOYP: u16 = 0xFF00;

// serial register
pub const REGISTER_SB: u16 = 0xFF01;
pub const REGISTER_SC: u16 = 0xFF02;

// timer register
pub const REGISTER_DIV: u16 = 0xFF04;
pub const REGISTER_TIMA: u16 = 0xFF05;
pub const REGISTER_TMA: u16 = 0xFF06;
pub const REGISTER_TAC: u16 = 0xFF07;

// interrupt register
pub const REGISTER_IF: u16 = 0xFF0F;
pub const REGISTER_IE: u16 = 0xFFFF;

// audio register
pub const REGISTER_NR10: u16 = 0xFF10;
pub const REGISTER_NR11: u16 = 0xFF11;
pub const REGISTER_NR12: u16 = 0xFF12;
pub const REGISTER_NR13: u16 = 0xFF13;
pub const REGISTER_NR14: u16 = 0xFF14;
pub const REGISTER_NR21: u16 = 0xFF16;
pub const REGISTER_NR22: u16 = 0xFF17;
pub const REGISTER_NR23: u16 = 0xFF18;
pub const REGISTER_NR24: u16 = 0xFF19;
pub const REGISTER_NR30: u16 = 0xFF1A;
pub const REGISTER_NR31: u16 = 0xFF1B;
pub const REGISTER_NR32: u16 = 0xFF1C;
pub const REGISTER_NR33: u16 = 0xFF1D;
pub const REGISTER_NR34: u16 = 0xFF1E;
pub const REGISTER_NR41: u16 = 0xFF20;
pub const REGISTER_NR42: u16 = 0xFF21;
pub const REGISTER_NR43: u16 = 0xFF22;
pub const REGISTER_NR44: u16 = 0xFF23;
pub const REGISTER_NR50: u16 = 0xFF24;
pub const REGISTER_NR51: u16 = 0xFF25;
pub const REGISTER_NR52: u16 = 0xFF26;

// video register
pub const REGISTER_LCDC: u16 = 0xFF40;
pub const REGISTER_STAT: u16 = 0xFF41;
pub const REGISTER_SCY: u16 = 0xFF42;
pub const REGISTER_SCX: u16 = 0xFF43;
pub const REGISTER_LY: u16 = 0xFF44;
pub const REGISTER_LYC: u16 = 0xFF45;
pub const REGISTER_DMA: u16 = 0xFF46;
pub const REGISTER_BGP: u16 = 0xFF47;
pub const REGISTER_OBP0: u16 = 0xFF48;
pub const REGISTER_OBP1: u16 = 0xFF49;
pub const REGISTER_WY: u16 = 0xFF4A;
pub const REGISTER_WX: u16 = 0xFF4B;
