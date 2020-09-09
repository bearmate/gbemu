use com::interfaces::IUnknown;
use com::sys::*;

com::interfaces! {
    #[uuid("267752d0-cfdf-492f-af35-b4ff62247e10")]
    pub unsafe interface IGbInstruction: IUnknown {
        unsafe fn to_string_w(&self, buffer: *mut u16, size: u32, required: *mut u32) -> HRESULT;
    }

    #[uuid("6a18a71e-9cd6-46f1-818e-edb60e46bb87")]
    pub unsafe interface IGbDisassembler: IUnknown {
        fn seek_address(&self, address: u16);
        fn get_address(&self) -> u16;
        unsafe fn disassemble_instruction(&self, instruction: *mut Box<IGbInstruction>) -> HRESULT;
    }

    #[uuid("9bba2ba0-8b32-4812-b546-6519597055e4")]
    pub unsafe interface IGbCpuContext: IUnknown {
        unsafe fn get_a(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_b(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_c(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_d(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_e(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_f(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_h(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_l(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_af(&self, register: *mut u16) -> HRESULT;
        unsafe fn get_bc(&self, register: *mut u16) -> HRESULT;
        unsafe fn get_de(&self, register: *mut u16) -> HRESULT;
        unsafe fn get_hl(&self, register: *mut u16) -> HRESULT;
        unsafe fn get_pc(&self, register: *mut u16) -> HRESULT;
        unsafe fn get_sp(&self, register: *mut u16) -> HRESULT;
    }

    #[uuid("05e6872c-a947-400a-ba8e-a5c6b81dfa0b")]
    pub unsafe interface IGbPpuContext: IUnknown {
        unsafe fn get_lcdc(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_stat(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_scy(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_scx(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_ly(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_lyc(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_wy(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_wx(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_dma(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_bgp(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_obp0(&self, register: *mut u8) -> HRESULT;
        unsafe fn get_obp1(&self, register: *mut u8) -> HRESULT;
    }

    #[uuid("70adfc4b-0b72-420e-b4ee-6aa01acbca2d")]
    pub unsafe interface IGbApuContext: IUnknown {
        // TODO
    }

    #[uuid("e9952d73-a386-492a-ab61-5ebcc995611a")]
    pub unsafe interface IGbEmulator: IUnknown {
        fn step_frame(&self) -> HRESULT;
        fn step_instruction(&self) -> HRESULT;
        unsafe fn get_frame_buffer(&self, buffer: *mut *const u8) -> HRESULT;
        unsafe fn get_cpu_context(&self, context: *mut Option<IGbCpuContext>) -> HRESULT;
        unsafe fn get_ppu_context(&self, context: *mut Option<IGbPpuContext>) -> HRESULT;
        unsafe fn get_apu_context(&self, context: *mut Option<IGbApuContext>) -> HRESULT;
        unsafe fn get_disassembler(&self, disassembler: *mut Option<IGbDisassembler>) -> HRESULT;
    }
}

const E_UNEXPECTED: HRESULT = -0x7FFF0001;
const E_ACCESSDENIED: HRESULT = -0x7FF8FFFB;

use std::cell::{RefCell, RefMut};
use std::rc::Rc;

com::class! {
    pub class GbEmulator: IGbEmulator {
        emulator: Rc<RefCell<crate::Emulator>>
    }

    impl IGbEmulator for GbEmulator {
        fn step_frame(&self) -> HRESULT {
            self.call(Self::_step_frame)
        }
        fn step_instruction(&self) -> HRESULT {
            self.call(Self::_step_instruction)
        }
        unsafe fn get_frame_buffer(&self, buffer: *mut *const u8) -> HRESULT {
            self.call(|emu| Self::_get_frame_buffer(emu, buffer))
        }
        unsafe fn get_cpu_context(&self, context: *mut Option<IGbCpuContext>) -> HRESULT {
            let emulator: Rc<RefCell<crate::Emulator>> = Rc::clone(&self.emulator);
            let ctx = GbCpuContext::allocate(Some(emulator));
            *context = ctx.query();
            if (*context).is_some() {
                NOERROR
            }
            else {
                E_UNEXPECTED
            }
        }
        unsafe fn get_ppu_context(&self, context: *mut Option<IGbPpuContext>) -> HRESULT {
            let emulator: Rc<RefCell<crate::Emulator>> = Rc::clone(&self.emulator);
            let ctx = GbPpuContext::allocate(Some(emulator));
            *context = ctx.query();
            if (*context).is_some() {
                NOERROR
            }
            else {
                E_UNEXPECTED
            }
        }
        unsafe fn get_apu_context(&self, _context: *mut Option<IGbApuContext>) -> HRESULT {
            E_UNEXPECTED
        }
        unsafe fn get_disassembler(&self, disassembler: *mut Option<IGbDisassembler>) -> HRESULT {
            let emulator: Rc<RefCell<crate::Emulator>> = Rc::clone(&self.emulator);
            let da = GbDisassembler::allocate(Some(emulator));
            *disassembler = da.query();
            if (*disassembler).is_some() {
                NOERROR
            }
            else {
                E_UNEXPECTED
            }
        }
    }
}

impl GbEmulator {
    fn call<'a, F>(&'a self, f: F) -> HRESULT
    where
        F: FnOnce(RefMut<'a, crate::Emulator>) -> HRESULT,
    {
        match self.emulator.try_borrow_mut().map(f) {
            Ok(res) => res,
            Err(_) => E_ACCESSDENIED,
        }
    }

    fn _step_frame(mut emu: RefMut<crate::Emulator>) -> HRESULT {
        emu.step_frame().map_err(|_| E_UNEXPECTED).err().unwrap_or(NOERROR)
    }
    fn _step_instruction(mut emu: RefMut<crate::Emulator>) -> HRESULT {
        emu.step_instruction().map_err(|_| E_UNEXPECTED).err().unwrap_or(NOERROR)
    }
    unsafe fn _get_frame_buffer(mut emu: RefMut<crate::Emulator>, buffer: *mut *const u8) -> HRESULT {
        emu.get_frame_buffer(&mut *buffer).map_err(|_| E_UNEXPECTED).err().unwrap_or(NOERROR)
    }
    
}

com::class! {
    pub class GbCpuContext: IGbCpuContext {
        emulator: Option<Rc<RefCell<crate::Emulator>>>
    }

    impl IGbCpuContext for GbCpuContext {
        unsafe fn get_a(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_b(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_c(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_d(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_e(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_f(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_h(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_l(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_af(&self, register: *mut u16) -> HRESULT {
            todo!()
        }
        unsafe fn get_bc(&self, register: *mut u16) -> HRESULT {
            todo!()
        }
        unsafe fn get_de(&self, register: *mut u16) -> HRESULT {
            todo!()
        }
        unsafe fn get_hl(&self, register: *mut u16) -> HRESULT {
            todo!()
        }
        unsafe fn get_pc(&self, register: *mut u16) -> HRESULT {
            todo!()
        }
        unsafe fn get_sp(&self, register: *mut u16) -> HRESULT {
            todo!()
        }
    }
}

com::class! {
    pub class GbPpuContext: IGbPpuContext {
        emulator: Option<Rc<RefCell<crate::Emulator>>>
    }

    impl IGbPpuContext for GbPpuContext {
        unsafe fn get_lcdc(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_stat(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_scy(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_scx(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_ly(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_lyc(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_wy(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_wx(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_dma(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_bgp(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_obp0(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
        unsafe fn get_obp1(&self, register: *mut u8) -> HRESULT {
            todo!()
        }
    }
}


com::class! {
    pub class GbDisassembler: IGbDisassembler {
        emulator: Option<Rc<RefCell<crate::Emulator>>>
    }

    impl IGbDisassembler for GbDisassembler {
        fn seek_address(&self, address: u16) {
            todo!()
        }
        fn get_address(&self) -> u16 {
            todo!()
        }
        unsafe fn disassemble_instruction(&self, instruction: *mut Box<IGbInstruction>) -> HRESULT {
            todo!()
        }
    }
}
