pub struct Register16<'a> {
    register: &'a mut u16,
}

impl<'a> Register16<'a> {
    pub fn set(&mut self, val: u16) {
        *self.register = val;
    }
    pub fn get(&self) -> u16 {
        *self.register
    }
}

enum Register8Position {
    Hi,
    Lo,
}

pub struct Register8<'a> {
    register: &'a mut u16,
    pos: Register8Position,
}

impl<'a> Register8<'a> {
    pub fn set(&mut self, val: u8) {
        match self.pos {
            Register8Position::Hi => {
                *self.register = ((*self.register) & 0x00FF) | ((val as u16) << 8)
            }
            Register8Position::Lo => {
                *self.register = ((*self.register) & 0xFF00) | ((val as u16) << 0)
            }
        }
    }
    pub fn get(&self) -> u8 {
        match self.pos {
            Register8Position::Hi => (((*self.register) & 0xFF00) >> 8) as u8,
            Register8Position::Lo => (((*self.register) & 0x00FF) >> 0) as u8,
        }
    }
}

pub struct FlagRegister<'a> {
    register: Register8<'a>,
}

impl<'a> FlagRegister<'a> {
    const FLAG_ZERO: u8 = 0b_1000_0000;
    const FLAG_SUBTRACTION: u8 = 0b_0100_0000;
    const FLAG_HALF_CARRY: u8 = 0b_0010_0000;
    const FLAG_CARRY: u8 = 0b_0001_0000;

    pub fn get(&self) -> u8 {
        self.register.get()
    }

    pub fn zero(&self) -> bool {
        self.register.get() & Self::FLAG_ZERO != 0
    }
    pub fn sub(&self) -> bool {
        self.register.get() & Self::FLAG_SUBTRACTION != 0
    }
    pub fn half_carry(&self) -> bool {
        self.register.get() & Self::FLAG_HALF_CARRY != 0
    }
    pub fn carry(&self) -> bool {
        self.register.get() & Self::FLAG_CARRY != 0
    }

    pub fn set_zero(&mut self, val: bool) {
        if val {
            self.register.set(self.register.get() | Self::FLAG_ZERO)
        } else {
            self.register
                .set(self.register.get() & (0xFF ^ Self::FLAG_ZERO))
        }
    }
    pub fn set_sub(&mut self, val: bool) {
        if val {
            self.register
                .set(self.register.get() | Self::FLAG_SUBTRACTION)
        } else {
            self.register
                .set(self.register.get() & (0xFF ^ Self::FLAG_SUBTRACTION))
        }
    }
    pub fn set_half_carry(&mut self, val: bool) {
        if val {
            self.register
                .set(self.register.get() | Self::FLAG_HALF_CARRY)
        } else {
            self.register
                .set(self.register.get() & (0xFF ^ Self::FLAG_HALF_CARRY))
        }
    }
    pub fn set_carry(&mut self, val: bool) {
        if val {
            self.register.set(self.register.get() | Self::FLAG_CARRY)
        } else {
            self.register
                .set(self.register.get() & (0xFF ^ Self::FLAG_CARRY))
        }
    }
}

pub struct Registers {
    af: u16,
    bc: u16,
    de: u16,
    hl: u16,
    sp: u16,
    pc: u16,
}

impl Registers {
    pub fn initialize() -> Registers {
        Registers {
            af: 0,
            bc: 0,
            de: 0,
            hl: 0,
            sp: 0,
            pc: 0x100,
        }
    }

    pub fn a(&mut self) -> Register8 {
        Register8 {
            register: &mut self.af,
            pos: Register8Position::Hi,
        }
    }
    pub fn b(&mut self) -> Register8 {
        Register8 {
            register: &mut self.bc,
            pos: Register8Position::Hi,
        }
    }
    pub fn c(&mut self) -> Register8 {
        Register8 {
            register: &mut self.bc,
            pos: Register8Position::Lo,
        }
    }
    pub fn d(&mut self) -> Register8 {
        Register8 {
            register: &mut self.de,
            pos: Register8Position::Hi,
        }
    }
    pub fn e(&mut self) -> Register8 {
        Register8 {
            register: &mut self.de,
            pos: Register8Position::Lo,
        }
    }
    pub fn h(&mut self) -> Register8 {
        Register8 {
            register: &mut self.hl,
            pos: Register8Position::Hi,
        }
    }
    pub fn l(&mut self) -> Register8 {
        Register8 {
            register: &mut self.hl,
            pos: Register8Position::Lo,
        }
    }
    fn f(&mut self) -> Register8 {
        Register8 {
            register: &mut self.af,
            pos: Register8Position::Lo,
        }
    }

    pub fn af(&mut self) -> Register16 {
        Register16 {
            register: &mut self.af,
        }
    }
    pub fn bc(&mut self) -> Register16 {
        Register16 {
            register: &mut self.bc,
        }
    }
    pub fn de(&mut self) -> Register16 {
        Register16 {
            register: &mut self.de,
        }
    }
    pub fn hl(&mut self) -> Register16 {
        Register16 {
            register: &mut self.hl,
        }
    }

    pub fn sp(&mut self) -> Register16 {
        Register16 {
            register: &mut self.sp,
        }
    }
    pub fn pc(&mut self) -> Register16 {
        Register16 {
            register: &mut self.pc,
        }
    }

    pub fn flags(&mut self) -> FlagRegister {
        FlagRegister { register: self.f() }
    }
}
