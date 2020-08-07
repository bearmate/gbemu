pub mod apu;
mod cartridge;
mod clock;
pub mod cpu;
mod interrupt;
mod memory;
mod mmu;
pub mod ppu;

use apu::Apu;
use cartridge::Cartridge;
use clock::Clock;
use cpu::Cpu;
use memory::WRam;
use ppu::Ppu;

pub use mmu::MemoryBus;

pub struct GameBoy {
    pub cpu: Cpu,
    pub ppu: Ppu,
    pub apu: Apu,
    pub cartridge: Option<Cartridge>,
    wram: WRam,
    clock: Clock,
}

impl GameBoy {
    pub fn tick(&mut self) {
        let bus = self.memory_bus();
        self.cpu.step(bus);
    }

    pub fn memory_bus(&mut self) -> MemoryBus {
        MemoryBus {
            seek_pos: 0,
            cartridge: &mut self.cartridge,
            ppu: &mut self.ppu,
            wram: &mut self.wram,
        }
    }
}
