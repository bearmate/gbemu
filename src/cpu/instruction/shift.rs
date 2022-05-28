use std::rc::Rc;

use crate::MemoryBus;

use super::{CpuState, Reg8};

#[derive(Debug)]
pub enum Rlca {
    None,
}

impl Rlca {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rla {
    None,
}

impl Rla {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rrca {
    None,
}

impl Rrca {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rra {
    None,
}

impl Rra {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rlc {
    R(Reg8), // rlc r
    HLI,     // rlc (HL)
}

impl Rlc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rl {
    R(Reg8), // rl r
    HLI,     // rl (HL)
}

impl Rl {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rrc {
    R(Reg8), // rrc r
    HLI,     // rrc (HL)
}

impl Rrc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rr {
    R(Reg8), // rr r
    HLI,     // rr (HL)
}

impl Rr {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Sla {
    R(Reg8), // sla r
    HLI,     // sla (HL)
}

impl Sla {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Sra {
    R(Reg8), // sra r
    HLI,     // sra (HL)
}

impl Sra {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Srl {
    R(Reg8), // srl r
    HLI,     // srl (HL)
}

impl Srl {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}
