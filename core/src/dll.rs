use crate::mmu;
pub use crate::Emulator;

use std::ffi::CString;
use std::os::raw::c_char;

#[repr(C)]
pub struct CpuContext {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub f: u8,
    pub h: u8,
    pub l: u8,
    pub pc: u16,
    pub sp: u16,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub enum Error {
    OK,
    UNKNOWN,
    BAD_PARAM,
}

macro_rules! ffi_safe {
    ($code:block) => {
        std::panic::catch_unwind(move || $code).unwrap_or(Error::UNKNOWN)
    };
}

macro_rules! check_ref {
    ($ptr:expr) => {
        if $ptr.is_null() {
            return Error::BAD_PARAM;
        } else {
            &mut *$ptr
        }
    };
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_CreateEmulator(ptr: *mut *mut Emulator) -> Error {
    ffi_safe!({
        let ptr = check_ref!(ptr);
        let emulator = Box::new(Emulator::new());
        *ptr = std::boxed::Box::leak(emulator);
        Error::OK
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_DestroyEmulator(emu: *mut Emulator) -> Error {
    ffi_safe!({
        let emu = check_ref!(emu);
        let emu = Box::from_raw(emu);
        drop(emu);
        Error::OK
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_GetCpuContext(emu: *mut Emulator, cpu: *mut CpuContext) -> Error {
    ffi_safe!({
        let emu = check_ref!(emu);
        let cpu = check_ref!(cpu);

        cpu.a = emu.cpu.registers.a().get();
        cpu.b = emu.cpu.registers.b().get();
        cpu.c = emu.cpu.registers.c().get();
        cpu.d = emu.cpu.registers.d().get();
        cpu.e = emu.cpu.registers.e().get();
        cpu.f = emu.cpu.registers.flags().get();
        cpu.h = emu.cpu.registers.h().get();
        cpu.l = emu.cpu.registers.l().get();
        cpu.pc = emu.cpu.registers.pc().get();
        cpu.sp = emu.cpu.registers.sp().get();

        Error::OK
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_StepEmulatorFrame(emu: *mut Emulator) -> Error {
    ffi_safe!({
        let emu = check_ref!(emu);
        // run for scanline 0
        while emu.mmu.video.ly.read() == 0 {
            emu.step().unwrap(); // TODO: error handling
        }
        // run until scanline 0 is reached again
        while emu.mmu.video.ly.read() != 0 {
            emu.step().unwrap(); // TODO: error handling
        }
        Error::OK
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_StepEmulatorInstruction(
    emu: *mut Emulator,
    frame_to_render: *mut u8,
) -> Error {
    ffi_safe!({
        let emu = check_ref!(emu);
        let frame_to_render = check_ref!(frame_to_render);
        let scanline = emu.mmu.video.ly.read();
        emu.step().unwrap(); // TODO: error handling
        if scanline > emu.mmu.video.ly.read() {
            *frame_to_render = 1;
        } else {
            *frame_to_render = 0;
        }
        Error::OK
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_GetFrameBuffer(
    emu: *mut Emulator,
    frame_buffer: *mut *const u8,
) -> Error {
    ffi_safe!({
        let emu = check_ref!(emu);
        let frame_buffer = check_ref!(frame_buffer);
        *frame_buffer = emu.ppu.frame_buffer_ptr();
        Error::OK
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_Disassemble(
    emu: *mut Emulator,
    address: u16,
    mut buffer: *mut u8,
    buffer_size: usize,
    required_size: *mut usize,
    instruction_length: *mut u16,
) -> Error {
    ffi_safe!({
        let emu = check_ref!(emu);
        let mut instr_len = 0;

        let text = emu.cpu.disassemble(address, &mut instr_len, &mut emu.mmu);
        let text = CString::new(text).unwrap(); // TODO: error handling

        let len = text.as_bytes_with_nul().len();

        if !required_size.is_null() {
            *required_size = len;
        }
        if !instruction_length.is_null() {
            *instruction_length = instr_len;
        }

        if buffer_size >= len && !buffer.is_null() {
            for c in text.as_bytes_with_nul() {
                *buffer = *c;
                buffer = buffer.offset(1);
            }
        }

        Error::OK
    })
}
