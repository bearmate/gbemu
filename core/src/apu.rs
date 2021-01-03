use crate::mmu::memory_map::*;
use crate::mmu::Mmu;
use bitflags::bitflags;

#[derive(Default)]
pub struct Apu;

impl Apu {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn run(&mut self, mmu: &mut Mmu, cycles: u8) {
        todo!()
    }
}

const AUDIO_WAVE_PATTERN_RAM_SIZE: usize =
    (AUDIO_WAVE_PATTERN_RAM_END - AUDIO_WAVE_PATTERN_RAM_START) as usize;

bitflags! {
    #[derive(Default)]
    struct SweepRegisterFlags: u8 {
        const TIME = 0b_0111_0000;
        /// 0 = frequency increase ; 1 = frequency decrease
        const MODE = 0b_0000_1000;
        const SHIFT_NUMBER = 0b_0000_0111;

        const READ_MASK = 0b_0111_1111;
        const WRITE_MASK = 0b_0111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct SoundLengthAndWavePatternFlags: u8 {
        const SOUND_LENGTH_DATA = 0b_0011_1111;
        const WAVE_PATTERN_DUTY = 0b_1100_0000;

        const READ_MASK = 0b_1100_0000;
        const WRITE_MASK = 0b_1111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct VolumeEnvelopeFlags: u8 {
        const SWEEP_NUMBER = 0b_0000_0111;
        const DIRECTION = 0b_0000_1000;
        const INITIAL_VOLUME = 0b_1111_0000;

        const READ_MASK = 0b_1111_1111;
        const WRITE_MASK = 0b_1111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct FrequencyHiFlags: u8 {
        const HI3 = 0b_0000_0111;
        const MODE = 0b_0100_0000;
        const INITIAL = 0b_1000_0000;

        const READ_MASK = 0b_0100_0000;
        const WRITE_MASK = 0b_1100_0111;
    }
}

bitflags! {
    #[derive(Default)]
    struct SoundOnOffFlags: u8 {
        const ON_OFF = 0b1000_0000;

        const READ_MASK = 0b_1000_0000;
        const WRITE_MASK = 0b_1000_0000;
    }
}

bitflags! {
    #[derive(Default)]
    struct SelectOutputLevelFlags: u8 {
        const OUTPUT_LEVEL = 0b_0110_0000;

        const READ_MASK = 0b_0110_0000;
        const WRITE_MASK = 0b_0110_0000;
    }
}

bitflags! {
    #[derive(Default)]
    struct SoundLengthFlags: u8 {
        const SOUND_LENGTH_DATA = 0b_0011_1111;

        const READ_MASK = 0b_0000_0000; // TODO: check if this is write-only
        const WRITE_MASK = 0b_0011_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct PolynomialCounterFlags: u8 {
        const FREQUENCY_RATIO = 0b_0000_0111;
        const COUNTER_STEP = 0b_0000_1000;
        const SHIFT_CLOCK_FREQUENCY = 0b_1111_0000;

        const READ_MASK = 0b_1111_1111;
        const WRITE_MASK = 0b_1111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct CounterConsecutiveAndInitialFlags: u8 {
        const COUNTER_CONSECUTIVE_SELECTION = 0b_0100_0000;
        const INITIAL = 0b_1000_0000;

        const READ_MASK = 0b_1100_0000;
        const WRITE_MASK = 0b_1100_0000;
    }
}

bitflags! {
    #[derive(Default)]
    struct ChannelControlFlags: u8 {
        const SO1_VOLUME = 0b_0000_0111;
        const VIN_TO_SO1 = 0b_0000_1000;
        const SO2_VOLUME = 0b_0111_0000;
        const VIN_TO_SO2 = 0b_1000_0000;

        const READ_MASK = 0b_1111_1111;
        const WRITE_MASK = 0b_1111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct OutputTerminalSelectionFlags: u8 {
        const SOUND1_TO_SO1 = 0b_0000_0001;
        const SOUND2_TO_SO1 = 0b_0000_0010;
        const SOUND3_TO_SO1 = 0b_0000_0100;
        const SOUND4_TO_SO1 = 0b_0000_1000;
        const SOUND1_TO_SO2 = 0b_0001_0000;
        const SOUND2_TO_SO2 = 0b_0010_0000;
        const SOUND3_TO_SO2 = 0b_0100_0000;
        const SOUND4_TO_SO2 = 0b_1000_0000;

        const READ_MASK = 0b_1111_1111;
        const WRITE_MASK = 0b_1111_1111;
    }
}

bitflags! {
    #[derive(Default)]
    struct SoundEnabledFlags: u8 {
        const SOUND_1 = 0b_0000_0001;
        const SOUND_2 = 0b_0000_0010;
        const SOUND_3 = 0b_0000_0100;
        const SOUND_4 = 0b_0000_1000;
        const SOUND_ALL = 0b_1000_0000;

        const READ_MASK = 0b_1000_1111;
        const WRITE_MASK = 0b_1000_0000;
    }
}

macro_rules! declare_audio_register {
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
}

declare_audio_register!(Nr10, SweepRegisterFlags);
declare_audio_register!(Nr11, SoundLengthAndWavePatternFlags);
declare_audio_register!(Nr12, VolumeEnvelopeFlags);

#[derive(Default)]
pub struct Nr13(u8);

impl Nr13 {
    pub fn read(&self) -> u8 {
        0 // write-only
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

declare_audio_register!(Nr14, FrequencyHiFlags);
declare_audio_register!(Nr21, SoundLengthAndWavePatternFlags);
declare_audio_register!(Nr22, VolumeEnvelopeFlags);

#[derive(Default)]
pub struct Nr23(u8);

impl Nr23 {
    pub fn read(&self) -> u8 {
        0 // write-only
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

declare_audio_register!(Nr24, FrequencyHiFlags);
declare_audio_register!(Nr30, SoundOnOffFlags);

#[derive(Default)]
pub struct Nr31(u8);

impl Nr31 {
    pub fn read(&self) -> u8 {
        self.0
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

declare_audio_register!(Nr32, SelectOutputLevelFlags);

#[derive(Default)]
pub struct Nr33(u8);

impl Nr33 {
    pub fn read(&self) -> u8 {
        0 // write-only
    }
    pub fn write(&mut self, byte: u8) {
        self.0 = byte;
    }
}

declare_audio_register!(Nr34, FrequencyHiFlags);

#[derive(Default)]
pub struct WavePatternRam {
    mem: [u8; AUDIO_WAVE_PATTERN_RAM_SIZE],
}

impl WavePatternRam {
    pub fn read(&self, address: usize) -> u8 {
        self.mem[address]
    }
    pub fn write(&mut self, address: usize, byte: u8) {
        self.mem[address] = byte;
    }
}

declare_audio_register!(Nr41, SoundLengthFlags);
declare_audio_register!(Nr42, VolumeEnvelopeFlags);
declare_audio_register!(Nr43, PolynomialCounterFlags);
declare_audio_register!(Nr44, CounterConsecutiveAndInitialFlags);
declare_audio_register!(Nr50, ChannelControlFlags);
declare_audio_register!(Nr51, OutputTerminalSelectionFlags);
declare_audio_register!(Nr52, SoundEnabledFlags);

#[derive(Default)]
pub struct SoundChannel1 {
    pub nr10: Nr10,
    pub nr11: Nr11,
    pub nr12: Nr12,
    pub nr13: Nr13,
    pub nr14: Nr14,
}

#[derive(Default)]
pub struct SoundChannel2 {
    pub nr21: Nr21,
    pub nr22: Nr22,
    pub nr23: Nr23,
    pub nr24: Nr24,
}

#[derive(Default)]
pub struct SoundChannel3 {
    pub nr30: Nr30,
    pub nr31: Nr31,
    pub nr32: Nr32,
    pub nr33: Nr33,
    pub nr34: Nr34,
    pub ram: WavePatternRam,
}

#[derive(Default)]
pub struct SoundChannel4 {
    pub nr41: Nr41,
    pub nr42: Nr42,
    pub nr43: Nr43,
    pub nr44: Nr44,
}

#[derive(Default)]
pub struct SoundControl {
    pub nr50: Nr50,
    pub nr51: Nr51,
    pub nr52: Nr52,
}

#[derive(Default)]
pub struct AudioRegister {
    pub ch1: SoundChannel1,
    pub ch2: SoundChannel2,
    pub ch3: SoundChannel3,
    pub ch4: SoundChannel4,
    pub ctrl: SoundControl,
}
