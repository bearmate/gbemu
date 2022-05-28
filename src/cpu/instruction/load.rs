#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::MemoryBus;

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
    HL_SPD(i8),        // ld HL, SP+dd
}

impl Ld {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Ldd {
    HLI_A, // ldd (HL), A
    A_HLI, // ldd A, (HL)
}

impl Ldd {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Ldi {
    HLI_A, // ldi (HL), A
    A_HLI, // ldi A, (HL)
}

impl Ldi {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Push {
    RR(Reg16), // push rr
}

impl Push {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Pop {
    RR(Reg16), // pop rr
}

impl Pop {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}
