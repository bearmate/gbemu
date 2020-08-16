//use crate::apu::Apu;
//use crate::cartridge::Cartridge;
//use crate::clock::Clock;
//use crate::cpu::Cpu;
//use crate::memory::WRam;
//use crate::mmu::MemoryBus;
//use crate::ppu::Ppu;

//struct Hardware {
//    pub cpu: Cpu,
//    pub ppu: Ppu,
//    pub apu: Apu,
//    pub cartridge: Option<Cartridge>,
//    wram: WRam,
//    clock: Clock,
//}

use crate::{Error, Result};
const FRAMEBUFFER_SIZE: usize = 160 * 144;

pub struct Emulator {
    dummy_frame_buffer: [u8; FRAMEBUFFER_SIZE],
}

impl Emulator {
    pub fn create(emulator: &mut *mut Emulator) -> Result<()> {
        *emulator = std::boxed::Box::leak(Box::new(Emulator::default()));
        Ok(())
    }
    pub unsafe fn destroy(emulator: *mut Emulator) -> Result<()> {
        if emulator.is_null() {
            Err(Error::BAD_PARAM)
        } else {
            let _ = Box::from_raw(emulator);
            Ok(())
        }
    }

    pub fn get_cpu_context(&self, context: &mut crate::CpuContext) -> Result<()> {
        context.a = 0xFF;
        context.b = 0xFF;
        context.c = 0xFF;
        context.d = 0xFF;
        context.e = 0xFF;
        context.f = 0xFF;
        context.h = 0xFF;
        context.l = 0xFF;
        context.pc = 0xFFFF;
        context.sp = 0xFFFF;
        Ok(())
    }

    pub fn step_frame(&mut self) -> Result<()> {
        while !self.step_instruction()? {}
        Ok(())
    }

    pub fn step_instruction(&mut self) -> Result<bool> {
        todo!()
    }

    pub fn get_frame_buffer(&self, frame_buffer: &mut *const u8) -> Result<()> {
        *frame_buffer = self.dummy_frame_buffer.as_ptr();
        Ok(())
    }
}

impl Default for Emulator {
    fn default() -> Self {
        Emulator {
            dummy_frame_buffer: [0x01; FRAMEBUFFER_SIZE],
        }
    }
}
