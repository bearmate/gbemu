#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::{clock, cpu::register::Flag, MemoryBus};

use super::{CpuState, Reg16, Reg8};

trait IntExt {
    type Half;

    fn hi(&self) -> Self::Half;
    fn lo(&self) -> Self::Half;

    fn combine(hi: Self::Half, lo: Self::Half) -> Self;
}

impl IntExt for u16 {
    type Half = u8;

    fn hi(&self) -> Self::Half {
        ((self >> 8) & 0xFF) as u8
    }
    fn lo(&self) -> Self::Half {
        ((self >> 0) & 0xFF) as u8
    }

    fn combine(hi: Self::Half, lo: Self::Half) -> Self {
        ((hi as u16) << 8) | ((lo as u16) << 0)
    }
}

pub trait ByteRepr {
    fn repr(self) -> u8;
    fn from_repr(byte: u8) -> Self;
}

impl ByteRepr for u8 {
    fn repr(self) -> u8 {
        self
    }

    fn from_repr(byte: u8) -> Self {
        byte
    }
}

impl ByteRepr for i8 {
    fn repr(self) -> u8 {
        unsafe { std::mem::transmute(self) }
    }
    fn from_repr(byte: u8) -> Self {
        unsafe { std::mem::transmute(byte) }
    }
}

pub struct Alu8 {
    pub hc: bool,
    pub c: bool,
}

impl Alu8 {
    fn new() -> Self {
        Alu8 {
            hc: false,
            c: false,
        }
    }

    pub fn add<Lhs: ByteRepr, Rhs: ByteRepr>(&mut self, lhs: Lhs, rhs: Rhs) -> Lhs {
        let carry = self.c as u8;
        let lhs = lhs.repr();
        let rhs = rhs.repr();

        let tmp = lhs ^ rhs;
        let result = tmp ^ carry;
        let carry = (lhs & rhs) | (tmp & carry);

        if (carry & 0b_0000_1000) != 0 {
            self.hc = true;
        }
        if (carry & 0b_1000_0000) != 0 {
            self.c = true;
        }

        let result = Lhs::from_repr(result);
        let carry = carry << 1;

        if carry != 0 {
            self.add(result, carry)
        } else {
            result
        }
    }
}

#[derive(Debug)]
pub enum LdHl {
    HL_SPD(i8), // ld HL, SP+dd
}

impl LdHl {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        let &LdHl::HL_SPD(val) = self;

        let val: u16 = unsafe { std::mem::transmute(val as i16) };

        let mut alu = Alu8::new();

        let lo = alu.add(cpu.sp().read().lo(), val.lo());

        // TODO: should these flags be set here?
        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);

        // TODO: are both or only the first operation performed before the tick?
        clock::tick().await;

        let hi = alu.add(cpu.sp().read().hi(), val.hi());

        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);

        cpu.hl().write(u16::combine(hi, lo));
    }
}

#[derive(Debug)]
pub enum Add {
    A_R(Reg8),    // add A, r
    A_N(u8),      // add A, nn
    A_HLI,        // add A, (HLI)
    HL_RR(Reg16), // add HL, rr
    SP_D(i8),     // add SP, dd
}

impl Add {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Add::A_R(src) => Self::add8(cpu.get(*src).read(), cpu),
            Add::A_N(val) => Self::add8(*val, cpu),
            Add::A_HLI => Self::add8(bus.read(cpu.hl().read()).await, cpu),
            Add::HL_RR(src) => Self::add16_hl(cpu.get(*src).read(), cpu).await,
            Add::SP_D(val) => Self::add16_sp(*val, cpu).await,
        }
    }

    fn add8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();

        let mut alu = Alu8::new();
        let result = alu.add(a, val);

        cpu.a().write(result);

        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::C, alu.c);
    }

    async fn add16(reg: Reg16, val: u16, cpu: Rc<CpuState>) {
        let mut alu = Alu8::new();

        let lo = alu.add(cpu.get(reg).read().lo(), val.lo());

        // TODO: should these flags be set here?
        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);

        // TODO: are both or only the first operation performed before the tick?
        clock::tick().await;

        let hi = alu.add(cpu.get(reg).read().hi(), val.hi());

        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);

        cpu.get(reg).write(u16::combine(hi, lo));
    }

    async fn add16_hl(val: u16, cpu: Rc<CpuState>) {
        Self::add16(Reg16::HL, val, cpu.clone()).await;

        cpu.flags().set(Flag::N, false);
        // leave Flag::Z untouched
    }

    async fn add16_sp(val: i8, cpu: Rc<CpuState>) {
        let val = unsafe { std::mem::transmute(val as i16) };

        Self::add16(Reg16::SP, val, cpu.clone()).await;

        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, false);
    }
}

#[derive(Debug)]
pub enum Adc {
    A_R(Reg8), // adc A, r
    A_N(u8),   // adc A, nn
    A_HLI,     // adc A, (HL)
}

impl Adc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Adc::A_R(src) => Self::adc8(cpu.get(*src).read(), cpu),
            Adc::A_N(val) => Self::adc8(*val, cpu),
            Adc::A_HLI => Self::adc8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn adc8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();

        let mut alu = Alu8::new();
        alu.c = cpu.flags().get(Flag::C);

        let result = alu.add(a, val);

        cpu.a().write(result);

        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum Sub {
    R(Reg8), // sub r
    N(u8),   // sub nn
    HLI,     // sub (HL)
}

impl Sub {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Sub::R(src) => Self::sub8(cpu.get(*src).read(), cpu),
            Sub::N(val) => Self::sub8(*val, cpu),
            Sub::HLI => Self::sub8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn sub8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();
        let val = val.wrapping_neg();

        let mut alu = Alu8::new();
        let result = alu.add(a, val);

        cpu.a().write(result);

        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, true);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum Sbc {
    A_R(Reg8), // sbc A, r
    A_N(u8),   // sbc A, nn
    A_HLI,     // sbc A, (HL)
}

impl Sbc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Sbc::A_R(src) => Self::sbc8(cpu.get(*src).read(), cpu),
            Sbc::A_N(val) => Self::sbc8(*val, cpu),
            Sbc::A_HLI => Self::sbc8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn sbc8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();
        let val = val.wrapping_neg();

        let mut alu = Alu8::new();
        alu.c = cpu.flags().get(Flag::C);

        let result = alu.add(a, val);

        cpu.a().write(result);

        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, true);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum And {
    R(Reg8), // and r
    N(u8),   // and nn
    HLI,     // and (HL)
}

impl And {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            And::R(src) => Self::and8(cpu.get(*src).read(), cpu),
            And::N(val) => Self::and8(*val, cpu),
            And::HLI => Self::and8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn and8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();
        let result = a & val;
        cpu.a().write(result);

        cpu.flags().set(Flag::C, false);
        cpu.flags().set(Flag::H, true);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum Or {
    R(Reg8), // or r
    N(u8),   // or nn
    HLI,     // or (HL)
}

impl Or {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Or::R(src) => Self::or8(cpu.get(*src).read(), cpu),
            Or::N(val) => Self::or8(*val, cpu),
            Or::HLI => Self::or8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn or8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();
        let result = a | val;
        cpu.a().write(result);

        cpu.flags().set(Flag::C, false);
        cpu.flags().set(Flag::H, false);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum Xor {
    R(Reg8), // xor r
    N(u8),   // xor nn
    HLI,     // xor (HL)
}

impl Xor {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Xor::R(src) => Self::xor8(cpu.get(*src).read(), cpu),
            Xor::N(val) => Self::xor8(*val, cpu),
            Xor::HLI => Self::xor8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn xor8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();
        let result = a ^ val;
        cpu.a().write(result);

        cpu.flags().set(Flag::C, false);
        cpu.flags().set(Flag::H, false);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum Cp {
    R(Reg8), // cp r
    N(u8),   // cp nn
    HLI,     // cp (HL)
}

impl Cp {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Cp::R(src) => Self::cp8(cpu.get(*src).read(), cpu),
            Cp::N(val) => Self::cp8(*val, cpu),
            Cp::HLI => Self::cp8(bus.read(cpu.hl().read()).await, cpu),
        }
    }

    fn cp8(val: u8, cpu: Rc<CpuState>) {
        let a = cpu.a().read();
        let val = val.wrapping_neg();

        let mut alu = Alu8::new();
        let result = alu.add(a, val);

        cpu.flags().set(Flag::C, alu.c);
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, true);
        cpu.flags().set(Flag::Z, result == 0);
    }
}

#[derive(Debug)]
pub enum Inc {
    R(Reg8),   // inc r
    HLI,       // inc (HL)
    RR(Reg16), // inc rr
}

impl Inc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Inc::R(src) => Self::inc_reg8(*src, cpu),
            Inc::HLI => Self::inc_hli(cpu, bus).await,
            Inc::RR(src) => Self::inc_reg16(*src, cpu).await,
        }
    }

    fn inc_reg8(reg: Reg8, cpu: Rc<CpuState>) {
        let val = cpu.get(reg).read();

        let mut alu = Alu8::new();
        let result = alu.add(val, 1u8);

        cpu.get(reg).write(result);

        // leave Flag::C untouched
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);
    }

    async fn inc_reg16(reg: Reg16, cpu: Rc<CpuState>) {
        // Likely uses 2 8-bit ALU operations, due to the extra cycle
        // Why does this not change any flags when the 8bit inc does?

        let lo = cpu.get(reg).lo().read();
        let (lo, carry) = lo.overflowing_add(1);

        // TODO: is the increment in the lo-part observable after 1 cycle?
        cpu.get(reg).lo().write(lo);

        clock::tick().await;

        let hi = cpu.get(reg).hi().read();
        let hi = hi.wrapping_add(carry as u8);

        cpu.get(reg).hi().write(hi);
    }

    async fn inc_hli(cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = bus.read(cpu.hl().read()).await;

        let mut alu = Alu8::new();
        let result = alu.add(val, 1u8);

        // TODO: at which cycle are these flags visible?
        // leave Flag::C untouched
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, result == 0);

        // TODO: does it change the operation if hl would change midway through?
        bus.write(cpu.hl().read(), result).await;
    }
}

#[derive(Debug)]
pub enum Dec {
    R(Reg8),   // dec r
    HLI,       // dec (HL)
    RR(Reg16), // dec rr
}

impl Dec {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Dec::R(src) => Self::dec_reg8(*src, cpu),
            Dec::HLI => Self::dec_hli(cpu, bus).await,
            Dec::RR(src) => Self::dec_reg16(*src, cpu).await,
        }
    }

    fn dec_reg8(reg: Reg8, cpu: Rc<CpuState>) {
        let val = cpu.get(reg).read();

        let mut alu = Alu8::new();
        let result = alu.add(val, -1i8);

        cpu.get(reg).write(result);

        // leave Flag::C untouched
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, true);
        cpu.flags().set(Flag::Z, result == 0);
    }

    async fn dec_reg16(reg: Reg16, cpu: Rc<CpuState>) {
        // Likely uses 2 8-bit ALU operations, due to the extra cycle
        // Why does this not change any flags when the 8bit dec does?

        let lo = cpu.get(reg).lo().read();
        let (lo, borrow) = lo.overflowing_sub(1);

        // TODO: is the increment in the lo-part observable after 1 cycle?
        cpu.get(reg).lo().write(lo);

        clock::tick().await;

        let hi = cpu.get(reg).hi().read();
        let hi = hi.wrapping_sub(borrow as u8);

        cpu.get(reg).hi().write(hi);
    }

    async fn dec_hli(cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = bus.read(cpu.hl().read()).await;

        let mut alu = Alu8::new();
        let result = alu.add(val, -1i8);

        // TODO: at which cycle are these flags visible?
        // leave Flag::C untouched
        cpu.flags().set(Flag::H, alu.hc);
        cpu.flags().set(Flag::N, true);
        cpu.flags().set(Flag::Z, result == 0);

        // TODO: does it change the operation if hl would change midway through?
        bus.write(cpu.hl().read(), result).await;
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_alu() {
        let mut alu = super::Alu8::new();

        assert!(alu.add(7u8, 8u8) == 15);
        assert!(alu.c == false && alu.hc == false);

        // TODO: are the carry flags here expected to be true?
        assert!(alu.add(3u8, -1i8) == 2);
        assert!(alu.c == true && alu.hc == true);

        alu.c = false;
        alu.hc = false;

        assert!(alu.add(15u8, 3u8) == 18);
        assert!(alu.c == false && alu.hc == true);

        assert!(alu.add(u8::MAX, 2u8) == 1);
        assert!(alu.c == true && alu.hc == true);
    }
}
