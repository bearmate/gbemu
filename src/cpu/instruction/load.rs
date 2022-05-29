#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::{clock, MemoryBus};

use super::{CpuState, Reg16, Reg8};

#[derive(Debug)]
pub enum Ld {
    R_R(Reg8, Reg8),   // ld r,r
    R_N(Reg8, u8),     // ld r,nn
    R_HLI(Reg8),       // ld r,(HL)
    HLI_R(Reg8),       // ld (HL), r
    HLI_N(u8),         // ld (HL), nn
    A_BCI,             // ld A, (BC)
    A_DEI,             // ld A, (DE)
    A_NNI(u16),        // ld A, (nnnn)
    BCI_A,             // ld (BC), A
    DEI_A,             // ld (DE), A
    NNI_A(u16),        // ld (nnnn), A
    A_HIN(u8),         // ld A, (FF00H+nn)
    HIN_A(u8),         // ld (FF00H+nn), A
    A_HIC,             // ld A, (FF00H+C)
    HIC_A,             // ld (FF00H+C), A
    RR_NN(Reg16, u16), // ld rr, nn
    NNI_SP(u16),       // ld (nnnn), SP
    SP_HL,             // ld SP, HL
}

impl Ld {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let hi = |offset: u8| 0xFF00 + offset as u16;

        match self {
            Ld::R_R(dst, src) => cpu.get(*dst).write(cpu.get(*src).read()),
            Ld::R_N(dst, val) => cpu.get(*dst).write(*val),
            Ld::R_HLI(dst) => cpu.get(*dst).write(bus.read(cpu.hl().read()).await),
            Ld::HLI_R(src) => bus.write(cpu.hl().read(), cpu.get(*src).read()).await,
            Ld::HLI_N(val) => bus.write(cpu.hl().read(), *val).await,
            Ld::A_BCI => cpu.a().write(bus.read(cpu.bc().read()).await),
            Ld::A_DEI => cpu.a().write(bus.read(cpu.de().read()).await),
            Ld::A_NNI(addr) => cpu.a().write(bus.read(*addr).await),
            Ld::BCI_A => bus.write(cpu.bc().read(), cpu.a().read()).await,
            Ld::DEI_A => bus.write(cpu.de().read(), cpu.a().read()).await,
            Ld::NNI_A(addr) => bus.write(*addr, cpu.a().read()).await,
            Ld::A_HIN(offset) => cpu.a().write(bus.read(hi(*offset)).await),
            Ld::HIN_A(offset) => bus.write(hi(*offset), cpu.a().read()).await,
            Ld::A_HIC => cpu.a().write(bus.read(hi(cpu.c().read())).await),
            Ld::HIC_A => bus.write(hi(cpu.c().read()), cpu.a().read()).await,
            Ld::RR_NN(dst, val) => cpu.get(*dst).write(*val),
            Ld::NNI_SP(addr) => bus.write_u16(*addr, cpu.sp().read()).await,
            Ld::SP_HL => {
                clock::tick().await;
                cpu.sp().write(cpu.hl().read());
            }
        }
    }
}

#[derive(Debug)]
pub enum Ldd {
    HLI_A, // ldd (HL), A
    A_HLI, // ldd A, (HL)
}

impl Ldd {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Ldd::HLI_A => {
                bus.write(cpu.hl().read(), cpu.a().read()).await;
                cpu.decr_hl(1);
            }
            Ldd::A_HLI => {
                cpu.a().write(bus.read(cpu.hl().read()).await);
                cpu.decr_hl(1);
            }
        }
    }
}

#[derive(Debug)]
pub enum Ldi {
    HLI_A, // ldi (HL), A
    A_HLI, // ldi A, (HL)
}

impl Ldi {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Ldi::HLI_A => {
                bus.write(cpu.hl().read(), cpu.a().read()).await;
                cpu.incr_hl(1);
            }
            Ldi::A_HLI => {
                cpu.a().write(bus.read(cpu.hl().read()).await);
                cpu.incr_hl(1);
            }
        }
    }
}

#[derive(Debug)]
pub enum Push {
    RR(Reg16), // push rr
}

impl Push {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let &Push::RR(reg) = self;

        // TODO: why does push take longer than pop?
        clock::tick().await;

        cpu.decr_sp(2);
        bus.write_u16(cpu.sp().read(), cpu.get(reg).read()).await;
    }
}

#[derive(Debug)]
pub enum Pop {
    RR(Reg16), // pop rr
}

impl Pop {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let &Pop::RR(reg) = self;

        cpu.get(reg).write(bus.read_u16(cpu.sp().read()).await);
        cpu.incr_sp(2);
    }
}
