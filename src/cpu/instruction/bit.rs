#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::{
    cpu::register::{Flag, Register8},
    MemoryBus,
};

use super::{CpuState, Reg8};

#[derive(Debug)]
pub enum Bit {
    N_R(u8, Reg8), // bit n,r
    N_HLI(u8),     // bit n, (HL)
}

impl Bit {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Bit::N_R(bit, reg) => Self::bit8(cpu.get(*reg).read(), *bit, cpu),
            Bit::N_HLI(bit) => Self::bit8(bus.read(cpu.hl().read()).await, *bit, cpu),
        }
    }

    fn bit8(val: u8, bit: u8, cpu: Rc<CpuState>) {
        let bit = (val & (1 << bit)) != 0;

        cpu.flags().set(Flag::H, true);
        cpu.flags().set(Flag::N, false);
        cpu.flags().set(Flag::Z, bit);
    }
}

#[derive(Debug)]
pub enum Set {
    N_R(u8, Reg8), // set n,r
    N_HLI(u8),     // set n, (HL)
}

impl Set {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Set::N_R(bit, reg) => Self::set8(cpu.get(*reg), *bit),
            Set::N_HLI(bit) => Self::set_hli(*bit, cpu, bus).await,
        }
    }

    fn set8(reg: Register8, bit: u8) {
        reg.write(reg.read() | (1 << bit))
    }

    async fn set_hli(bit: u8, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = bus.read(cpu.hl().read()).await;
        let val = val | (1 << bit);
        bus.write(cpu.hl().read(), val).await;
    }
}

#[derive(Debug)]
pub enum Res {
    N_R(u8, Reg8), // res n,r
    N_HLI(u8),     // res n, (HL)
}

impl Res {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Res::N_R(bit, reg) => Self::res8(cpu.get(*reg), *bit),
            Res::N_HLI(bit) => Self::res_hli(*bit, cpu, bus).await,
        }
    }

    fn res8(reg: Register8, bit: u8) {
        reg.write(reg.read() & !(1 << bit))
    }

    async fn res_hli(bit: u8, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = bus.read(cpu.hl().read()).await;
        let val = val & !(1 << bit);
        bus.write(cpu.hl().read(), val).await;
    }
}
