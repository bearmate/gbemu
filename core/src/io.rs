use crate::mmu::memory_map::*;

pub mod audio;
pub mod interrupt;
pub mod joypad;
pub mod serial;
pub mod timer;
pub mod video;

const IO_JOYPAD_START: u16 = 0xFF00;
const IO_JOYPAD_END: u16 = 0xFF00;

const IO_SERIAL_START: u16 = 0xFF01;
const IO_SERIAL_END: u16 = 0xFF02;

const IO_TIMER_START: u16 = 0xFF04;
const IO_TIMER_END: u16 = 0xFF07;

const IO_INTERRUPT_START: u16 = 0xFF0F;
const IO_INTERRUPT_END: u16 = 0xFF0F;

const IO_AUDIO_START: u16 = 0xFF10;
const IO_AUDIO_END: u16 = 0xFF3F;

const IO_VIDEO_START: u16 = 0xFF40;
const IO_VIDEO_END: u16 = 0xFF4B;

#[derive(Default)]
pub struct Io {
    pub joypad: joypad::Joypad,
    pub serial: serial::Serial,
    pub timer: timer::Timer,
    pub interrupt: interrupt::Interrupt,
    pub audio: audio::Audio,
    pub video: video::Video,
}

const BEFORE_IO: u16 = IO_START - 1;
const AFTER_IO: u16 = IO_END + 1;

impl Io {
    pub unsafe fn read_byte(&self, address: u16) -> u8 {
        match address {
            0..=BEFORE_IO => std::hint::unreachable_unchecked(),
            IO_JOYPAD_START..=IO_JOYPAD_END => self.joypad.read_byte(address),
            IO_SERIAL_START..=IO_SERIAL_END => self.serial.read_byte(address),
            IO_TIMER_START..=IO_TIMER_END => self.timer.read_byte(address),
            IO_INTERRUPT_START..=IO_INTERRUPT_END => self.interrupt.read_byte(address),
            IO_AUDIO_START..=IO_AUDIO_END => self.audio.read_byte(address),
            IO_VIDEO_START..=IO_VIDEO_END => self.video.read_byte(address),
            AFTER_IO..=0xFFFF => std::hint::unreachable_unchecked(),
            _ => 0,
        }
    }
    pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
        match address {
            0..=BEFORE_IO => std::hint::unreachable_unchecked(),
            IO_JOYPAD_START..=IO_JOYPAD_END => self.joypad.write_byte(address, byte),
            IO_SERIAL_START..=IO_SERIAL_END => self.serial.write_byte(address, byte),
            IO_TIMER_START..=IO_TIMER_END => self.timer.write_byte(address, byte),
            IO_INTERRUPT_START..=IO_INTERRUPT_END => self.interrupt.write_byte(address, byte),
            IO_AUDIO_START..=IO_AUDIO_END => self.audio.write_byte(address, byte),
            IO_VIDEO_START..=IO_VIDEO_END => {
                self.video.write_byte(address, byte);
                if self.video.check_interrupt() {
                    self.interrupt.trigger_lcd_stat();
                }
            }
            AFTER_IO..=0xFFFF => std::hint::unreachable_unchecked(),
            _ => (),
        }
    }
}
