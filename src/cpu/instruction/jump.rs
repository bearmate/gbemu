#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::MemoryBus;

use super::CpuState;

#[derive(Debug)]
pub enum Condition {
    NZ,
    Z,
    NC,
    C,
}

#[derive(Debug)]
pub enum Jp {
    NN(u16),              // jp nnnn
    HL,                   // jp HL
    F_NN(Condition, u16), // jp f, nnnn
}

impl Jp {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Jr {
    PCD(i8),              // jr PC+dd
    F_PCD(Condition, i8), // jr f, PC+dd
}

impl Jr {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Call {
    NN(u16),              // call nnnn
    F_NN(Condition, u16), // call f, nnnn
}

impl Call {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Ret {
    None,         // ret
    F(Condition), // ret f
}

impl Ret {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Reti {
    None, // reti
}

impl Reti {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Rst {
    N(u8), // rst nn
}

impl Rst {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}
