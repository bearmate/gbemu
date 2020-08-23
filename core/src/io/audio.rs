const AUDIO_REGISTER_NR10: u16 = 0xFF10;
const AUDIO_REGISTER_NR11: u16 = 0xFF11;
const AUDIO_REGISTER_NR12: u16 = 0xFF12;
const AUDIO_REGISTER_NR13: u16 = 0xFF13;
const AUDIO_REGISTER_NR14: u16 = 0xFF14;

const AUDIO_REGISTER_NR21: u16 = 0xFF16;
const AUDIO_REGISTER_NR22: u16 = 0xFF17;
const AUDIO_REGISTER_NR23: u16 = 0xFF18;
const AUDIO_REGISTER_NR24: u16 = 0xFF19;
const AUDIO_REGISTER_NR30: u16 = 0xFF1A;
const AUDIO_REGISTER_NR31: u16 = 0xFF1B;
const AUDIO_REGISTER_NR32: u16 = 0xFF1C;
const AUDIO_REGISTER_NR33: u16 = 0xFF1D;
const AUDIO_REGISTER_NR34: u16 = 0xFF1E;

const AUDIO_REGISTER_NR41: u16 = 0xFF20;
const AUDIO_REGISTER_NR42: u16 = 0xFF21;
const AUDIO_REGISTER_NR43: u16 = 0xFF22;
const AUDIO_REGISTER_NR44: u16 = 0xFF23;
const AUDIO_REGISTER_NR50: u16 = 0xFF24;
const AUDIO_REGISTER_NR51: u16 = 0xFF25;
const AUDIO_REGISTER_NR52: u16 = 0xFF26;

const AUDIO_WAVE_PATTERN_RAM_START: u16 = 0xFF30;
const AUDIO_WAVE_PATTERN_RAM_END: u16 = 0xFF3F;

#[derive(Default)]
pub struct Registers;

#[derive(Default)]
pub struct WavePatternRam;

#[derive(Default)]
pub struct Audio {
    pub registers: Registers,
    pub wave_pattern_ram: WavePatternRam,
}

impl Audio {
    pub unsafe fn read_byte(&self, _address: u16) -> u8 {
        // TODO
        0
    }
    pub unsafe fn write_byte(&mut self, _address: u16, _byte: u8) {
        // TODO
    }
}
