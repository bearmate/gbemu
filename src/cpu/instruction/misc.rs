use std::rc::Rc;

use crate::MemoryBus;

use super::{CpuState, Reg8};

#[derive(Debug)]
pub enum Swap {
    R(Reg8), // swap r
    HLI,     // swap (HL)
}

impl Swap {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Daa {
    None,
}

impl Daa {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Cpl {
    None,
}

impl Cpl {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Ccf {
    None,
}

impl Ccf {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Scf {
    None,
}

impl Scf {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Nop {
    None,
}

impl Nop {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Halt {
    None,
}

impl Halt {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Stop {
    None,
}

impl Stop {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Di {
    None,
}

impl Di {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Ei {
    None,
}

impl Ei {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}
