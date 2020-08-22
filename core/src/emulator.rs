use crate::cpu::Cpu;
use crate::mmu::MemoryBus;
use crate::ppu::Ppu;
use crate::apu::Apu;
use crate::{Error, Result};


#[derive(Default)]
struct Hardware {
    cpu: Cpu,
    ppu: Ppu,
    _apu: Apu,

    bus: MemoryBus,
}


#[derive(Default)]
pub struct Emulator {
    hardware: Hardware,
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

    pub fn get_cpu_context(&mut self, context: &mut crate::CpuContext) -> Result<()> {
        let regs = &mut self.hardware.cpu.registers;

        context.a = regs.a().get();
        context.b = regs.b().get();
        context.c = regs.c().get();
        context.d = regs.d().get();
        context.e = regs.e().get();
        context.f = regs.flags().get();
        context.h = regs.h().get();
        context.l = regs.l().get();
        context.pc = regs.pc().get();
        context.sp = regs.sp().get();
        Ok(())
    }

    pub fn step_frame(&mut self) -> Result<()> {
        while self.step_instruction()? != crate::EmuEvent::FrameFinished {}
        Ok(())
    }

    pub fn step_instruction(&mut self) -> Result<crate::EmuEvent> {
        let hardware = &mut self.hardware;
        let cpu = &mut hardware.cpu;
        let ppu = &mut hardware.ppu;
        let bus = &mut hardware.bus;
        
        let cycles = cpu.step(bus);
        let event = ppu.step(bus, cycles);

        Ok(event)
    }

    pub fn get_frame_buffer(&mut self, frame_buffer: &mut *const u8) -> Result<()> {
        *frame_buffer = self.hardware.ppu.frame_buffer_ptr();
        Ok(())
    }
}
