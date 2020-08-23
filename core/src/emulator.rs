use crate::apu::Apu;
use crate::cpu::Cpu;
use crate::mmu::MemoryBus;
use crate::ppu::Ppu;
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
        let mut emu = Box::new(Emulator::default());

        // TODO: do not load here
        let boot_rom: &'static [u8] = include_bytes!("..\\dmg_boot.bin");
        emu.hardware.bus.load_boot_rom(boot_rom).unwrap();

        let dummy_cartridge: &'static [u8] = include_bytes!("..\\dummy_cartridge.bin");
        emu.hardware.bus.cartridge = Some(crate::cartridge::Cartridge::load_dummy(dummy_cartridge));

        *emulator = std::boxed::Box::leak(emu);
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

        // TODO: handle interrupts

        let cycles = cpu.step(bus);
        let event = ppu.step(bus, cycles);

        Ok(event)
    }

    pub fn get_frame_buffer(&mut self, frame_buffer: &mut *const u8) -> Result<()> {
        *frame_buffer = self.hardware.ppu.frame_buffer_ptr();
        Ok(())
    }

    pub unsafe fn disassemble(&mut self, address: u16, mut buffer: *mut std::os::raw::c_char, buffer_size: usize, required: *mut usize, instruction_length: &mut u16) -> Result<()> {
        let cpu = &mut self.hardware.cpu;
        let bus = &mut self.hardware.bus;
        let disassembled: String = cpu.disassemble(address, instruction_length, bus);
        let disassembled = std::ffi::CString::new(disassembled).unwrap();
        let disassembled = disassembled.as_bytes_with_nul();
        let required_bytes = disassembled.len();
        if !required.is_null() {
            *required = required_bytes;
        }
        if buffer_size < required_bytes {
            return Err(Error::BUFFER_TO_SMALL);
        }

        for ch in disassembled {
            *buffer = std::mem::transmute(*ch);
            buffer = buffer.offset(1);
        }

        Ok(())
    }
}
