use std::cell::Cell;

#[derive(Debug)]
pub enum Flag {
    Z, // zero
    N, // subtract
    H, // half carry
    C, // carry
}

impl Flag {
    fn bit(&self) -> usize {
        match self {
            Flag::Z => 7,
            Flag::N => 6,
            Flag::H => 5,
            Flag::C => 4,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Reg8 {
    A,
    B,
    C,
    D,
    E,
    // F: flags register
    H,
    L,
}

#[derive(Debug, Clone, Copy)]
pub enum Reg16 {
    AF,
    BC,
    DE,
    HL,
    SP,
    // PC: program counter
}

pub trait RegName<'a> {
    type RegType: 'a;

    fn get(&self, registers: &'a RegisterSet) -> Self::RegType;
}

impl<'a> RegName<'a> for Reg8 {
    type RegType = Register8<'a>;

    fn get(&self, registers: &'a RegisterSet) -> Self::RegType {
        match self {
            Reg8::A => registers.a(),
            Reg8::B => registers.b(),
            Reg8::C => registers.c(),
            Reg8::D => registers.d(),
            Reg8::E => registers.e(),
            Reg8::H => registers.h(),
            Reg8::L => registers.l(),
        }
    }
}

impl<'a> RegName<'a> for Reg16 {
    type RegType = &'a Register16;

    fn get(&self, registers: &'a RegisterSet) -> Self::RegType {
        match self {
            Reg16::AF => registers.af(),
            Reg16::BC => registers.bc(),
            Reg16::DE => registers.de(),
            Reg16::HL => registers.hl(),
            Reg16::SP => registers.sp(),
        }
    }
}

#[derive(Debug)]
pub struct RegisterSet {
    af: Register16,
    bc: Register16,
    de: Register16,
    hl: Register16,
    sp: Register16,
    pc: Register16,
}

impl RegisterSet {
    pub fn get<'a, R: RegName<'a>>(&'a self, reg: R) -> R::RegType {
        reg.get(self)
    }

    pub fn af(&self) -> &Register16 {
        &self.af
    }
    pub fn bc(&self) -> &Register16 {
        &self.bc
    }
    pub fn de(&self) -> &Register16 {
        &self.de
    }
    pub fn hl(&self) -> &Register16 {
        &self.hl
    }
    pub fn sp(&self) -> &Register16 {
        &self.sp
    }
    pub fn pc(&self) -> &Register16 {
        &self.pc
    }

    pub fn a(&self) -> Register8 {
        self.af.hi()
    }
    pub fn b(&self) -> Register8 {
        self.bc.hi()
    }
    pub fn c(&self) -> Register8 {
        self.bc.lo()
    }
    pub fn d(&self) -> Register8 {
        self.de.hi()
    }
    pub fn e(&self) -> Register8 {
        self.de.lo()
    }
    pub fn h(&self) -> Register8 {
        self.hl.hi()
    }
    pub fn l(&self) -> Register8 {
        self.hl.lo()
    }

    pub fn incr_pc(&self, incr: u16) {
        let pc = self.pc.read();
        self.pc.write(pc + incr);
    }

    pub fn incr_sp(&self, incr: u16) {
        let sp = self.sp.read();
        self.sp.write(sp + incr);
    }
    pub fn decr_sp(&self, decr: u16) {
        let sp = self.sp.read();
        self.sp.write(sp - decr);
    }

    pub fn incr_hl(&self, incr: u16) {
        let hl = self.hl().read();
        self.hl().write(hl + incr);
    }
    pub fn decr_hl(&self, decr: u16) {
        let hl = self.hl().read();
        self.hl().write(hl - decr);
    }

    pub fn flags(&self) -> FlagRegister {
        FlagRegister { reg: self.af.lo() }
    }
}

impl Default for RegisterSet {
    fn default() -> Self {
        RegisterSet {
            af: Register16::default(),
            bc: Register16::default(),
            de: Register16::default(),
            hl: Register16::default(),
            sp: Register16::default(),
            pc: Register16::new(0x100),
        }
    }
}

#[derive(Debug, Default)]
pub struct Register16 {
    reg: Cell<u16>,
}

impl Register16 {
    pub fn new(val: u16) -> Self {
        Register16 {
            reg: Cell::new(val),
        }
    }

    pub fn read(&self) -> u16 {
        self.reg.get()
    }
    pub fn write(&self, val: u16) {
        self.reg.set(val)
    }

    pub fn lo(&self) -> Register8 {
        Register8 {
            reg: self,
            pos: BytePos::Lo,
        }
    }
    pub fn hi(&self) -> Register8 {
        Register8 {
            reg: self,
            pos: BytePos::Hi,
        }
    }
}

enum BytePos {
    Hi,
    Lo,
}

pub struct Register8<'a> {
    reg: &'a Register16,
    pos: BytePos,
}

impl<'a> Register8<'a> {
    fn shift(&self) -> usize {
        match self.pos {
            BytePos::Hi => 8,
            BytePos::Lo => 0,
        }
    }

    pub fn read(&self) -> u8 {
        (self.reg.read() >> self.shift()) as u8
    }
    pub fn write(&self, val: u8) {
        let reg = self.reg.read();
        let shift = self.shift();
        let reg = (reg & !(0xFF << shift)) | ((val as u16) << shift);
        self.reg.write(reg)
    }
}

pub struct FlagRegister<'a> {
    reg: Register8<'a>,
}

impl<'a> FlagRegister<'a> {
    fn _set(&self, bit: usize) {
        let f = self.reg.read();
        let f = f | (1 << bit);
        self.reg.write(f)
    }
    fn _reset(&self, bit: usize) {
        let f = self.reg.read();
        let f = f & !(1 << bit);
        self.reg.write(f)
    }
    fn _get(&self, bit: usize) -> bool {
        let f = self.reg.read();
        let f = f & (1 << bit);
        f != 0
    }

    pub fn get(&self, flag: Flag) -> bool {
        self._get(flag.bit())
    }
    pub fn set(&self, flag: Flag, set: bool) {
        if set {
            self._set(flag.bit())
        } else {
            self._reset(flag.bit())
        }
    }
}
