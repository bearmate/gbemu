//#[cfg(crate_type = "cdylib")]
mod dll;

pub mod apu;
pub mod cpu;
pub mod mmu;
pub mod ppu;

pub mod cartridge;
pub mod interrupt;
pub mod joypad;
pub mod memory;
pub mod serial;
pub mod timer;

use apu::Apu;
use cpu::Cpu;
use mmu::Mmu;
use ppu::Ppu;

pub const FRAME_BUFFER_SIZE: usize = 160 * 144;
pub const FRAME_BUFFER_PIXEL_OFF: u8 = 0x00;
pub const FRAME_BUFFER_PIXEL_DARKEST: u8 = 0x01;
pub const FRAME_BUFFER_PIXEL_DARK: u8 = 0x02;
pub const FRAME_BUFFER_PIXEL_LIGHT: u8 = 0x03;
pub const FRAME_BUFFER_PIXEL_LIGHTEST: u8 = 0x04;

#[derive(Default)]
pub struct Emulator {
    pub cpu: Cpu,
    pub ppu: Ppu,
    pub apu: Apu,

    pub mmu: Mmu,
}

impl Emulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn step(&mut self) -> Result<(), cpu::CpuError> {
        // TODO: handle events
        let step = self.cpu.step(&mut self.mmu)?;
        let _ = self.ppu.execute(&mut self.mmu, step.cycles);
        // let _ = self.apu.run(&mut self.mmu, step.cycles);

        Ok(())
    }
}
