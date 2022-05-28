#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::MemoryBus;

use super::{CpuState, Reg8};

#[derive(Debug)]
pub enum Bit {
    N_R(u8, Reg8), // bit n,r
    N_HLI(u8),     // bit n, (HL)
}

impl Bit {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Set {
    N_R(u8, Reg8), // set n,r
    N_HLI(u8),     // set n, (HL)
}

impl Set {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}

#[derive(Debug)]
pub enum Res {
    N_R(u8, Reg8), // res n,r
    N_HLI(u8),     // res n, (HL)
}

impl Res {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        todo!()
    }
}
