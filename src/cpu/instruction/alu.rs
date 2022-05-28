#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::{cpu::register::Flag, MemoryBus};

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

struct Alu {
    cpu: Rc<CpuState>,
}

impl Alu {
    fn new(cpu: Rc<CpuState>) -> Self {
        Alu { cpu }
    }

    fn add_bit(lhs: bool, rhs: bool, carry: bool) -> (bool, bool) {
        match (lhs, rhs, carry) {
            (true, true, true) => (true, true),
            (true, true, false) | (true, false, true) | (false, true, true) => (false, true),
            (true, false, false) | (false, true, false) | (false, false, true) => (true, false),
            (false, false, false) => (false, false),
        }
    }

    fn add(&self, lhs: u8, rhs: u8, mut carry: bool) -> (u8, bool) {
        let mut result = 0;

        for i in 0..4 {
            let lhs = (lhs & (1 << i)) != 0;
            let rhs = (rhs & (1 << i)) != 0;

            let (bit, c) = Self::add_bit(lhs, rhs, carry);

            result |= (bit as u8) << i;
            carry = c;
        }

        self.cpu.flags().set(Flag::H, carry);

        for i in 4..8 {
            let lhs = (lhs & (1 << i)) != 0;
            let rhs = (rhs & (1 << i)) != 0;

            let (bit, c) = Self::add_bit(lhs, rhs, carry);

            result |= (bit as u8) << i;
            carry = c;
        }

        self.cpu.flags().set(Flag::C, carry);

        (result, carry)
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
        use Add::*;

        match self {
            A_R(src) => self.add8(cpu.get(*src).read(), cpu), // 4 cycles
            A_N(val) => self.add8(*val, cpu),                 // 8 cycles
            A_HLI => self.add8(bus.read(cpu.hl().read()).await, cpu), // 8 cycles
            HL_RR(src) => self.add16_hl(cpu.get(*src).read(), cpu).await, // 8 cycles
            SP_D(val) => self.add16_sp(*val, cpu).await,      // 16 cycles
        }
    }

    fn add8(&self, val: u8, cpu: Rc<CpuState>) {
        todo!()
    }

    async fn add16_hl(&self, val: u16, cpu: Rc<CpuState>) {
        todo!()
    }

    async fn add16_sp(&self, val: i8, cpu: Rc<CpuState>) {
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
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
        todo!()
    }
}
