pub(crate) mod util;

mod ffi;

mod apu;
mod cartridge;
mod cpu;
mod emulator;
mod interrupt;
mod io;
mod memory;
mod mmu;
mod ppu;

pub use emulator::Emulator;

macro_rules! try_catch {
    ($f:expr) => {
        match std::panic::catch_unwind($f) {
            Ok(result) => match result {
                Ok(_) => crate::Error::OK,
                Err(e) => e,
            },
            Err(_) => crate::Error::UNKNOWN,
        }
    };
}

unsafe fn check_ref<'a, T>(reference: *mut T) -> Result<&'a mut T> {
    if reference.is_null() {
        Err(Error::BAD_PARAM)
    } else {
        Ok(&mut *reference)
    }
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub enum Error {
    OK,
    UNKNOWN,
    BAD_PARAM,
    BUFFER_TO_SMALL,
}

type Result<T> = std::result::Result<T, Error>;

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

pub const FRAME_BUFFER_SIZE: usize = 160 * 144;
pub const FRAME_BUFFER_PIXEL_OFF: u8 = 0x00;
pub const FRAME_BUFFER_PIXEL_DARKEST: u8 = 0x01;
pub const FRAME_BUFFER_PIXEL_DARK: u8 = 0x02;
pub const FRAME_BUFFER_PIXEL_LIGHT: u8 = 0x03;
pub const FRAME_BUFFER_PIXEL_LIGHTEST: u8 = 0x04;

#[repr(C)]
#[derive(PartialEq, Eq)]
pub enum EmuEvent {
    None,
    FrameFinished,
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_CreateEmulator(emulator: *mut *mut Emulator) -> Error {
    try_catch!(|| Emulator::create(check_ref(emulator)?))
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_DestroyEmulator(emulator: *mut Emulator) -> Error {
    try_catch!(|| Emulator::destroy(emulator))
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_StepEmulatorFrame(emulator: *mut Emulator) -> Error {
    try_catch!(|| check_ref(emulator)?.step_frame())
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_StepEmulatorInstruction(
    emulator: *mut Emulator,
    frame_finished: *mut u8,
) -> Error {
    try_catch!(|| {
        check_ref(emulator)?
            .step_instruction()
            .map(|b| *frame_finished = b as u8)
    })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_GetFrameBuffer(
    emulator: *mut Emulator,
    frame_buffer: *mut *const u8,
) -> Error {
    try_catch!(|| { check_ref(emulator)?.get_frame_buffer(check_ref(frame_buffer)?) })
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_GetCpuContext(
    emulator: *mut Emulator,
    context: *mut CpuContext,
) -> Error {
    try_catch!(|| check_ref(emulator)?.get_cpu_context(check_ref(context)?))
}

#[no_mangle]
pub unsafe extern "C" fn GBEMU_Disassemble(
    emulator: *mut Emulator,
    address: u16,
    buffer: *mut std::os::raw::c_char,
    buffer_size: usize,
    required: *mut usize,
    instruction_length: *mut u16,
) -> Error {
    try_catch!(|| check_ref(emulator)?.disassemble(address, buffer, buffer_size, required, check_ref(instruction_length)?))
}
