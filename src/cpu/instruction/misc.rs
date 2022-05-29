use std::rc::Rc;

use crate::{cpu::register::Flag, MemoryBus};

use super::{CpuState, Reg8};

#[derive(Debug)]
pub enum Swap {
    R(Reg8), // swap r
    HLI,     // swap (HL)
}

impl Swap {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Swap::R(reg) => {
                let reg = cpu.get(*reg);
                reg.write(reg.read().rotate_left(4));
            }
            Swap::HLI => {
                let val = bus.read(cpu.hl().read()).await;
                bus.write(cpu.hl().read(), val.rotate_left(4)).await;
            }
        }
    }
}

#[derive(Debug)]
pub enum Daa {
    None,
}

impl Daa {
    pub async fn execute(&self, _cpu: Rc<CpuState>, _bus: Rc<MemoryBus>) {
        unimplemented!("DAA is not implemented yet")
    }
}

#[derive(Debug)]
pub enum Cpl {
    None,
}

impl Cpl {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        cpu.a().write(!cpu.a().read());

        cpu.flags().set(Flag::H, true);
        cpu.flags().set(Flag::N, true);
    }
}

#[derive(Debug)]
pub enum Ccf {
    None,
}

impl Ccf {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        cpu.flags().set(Flag::C, !cpu.flags().get(Flag::C));
        cpu.flags().set(Flag::H, false);
        cpu.flags().set(Flag::N, false);
    }
}

#[derive(Debug)]
pub enum Scf {
    None,
}

impl Scf {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        cpu.flags().set(Flag::C, true);
        cpu.flags().set(Flag::H, false);
        cpu.flags().set(Flag::N, false);
    }
}

#[derive(Debug)]
pub enum Nop {
    None,
}

impl Nop {
    pub async fn execute(&self, _: Rc<CpuState>, _: Rc<MemoryBus>) {}
}

#[derive(Debug)]
pub enum Halt {
    None,
}

impl Halt {
    pub async fn execute(&self, _cpu: Rc<CpuState>, _bus: Rc<MemoryBus>) {
        unimplemented!("HALT not implemented yet")
    }
}

#[derive(Debug)]
pub enum Stop {
    None,
}

impl Stop {
    pub async fn execute(&self, _cpu: Rc<CpuState>, _bus: Rc<MemoryBus>) {
        unimplemented!("STOP not implemented yet")
    }
}

#[derive(Debug)]
pub enum Di {
    None,
}

impl Di {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        cpu.enable_interrupts(false);
    }
}

#[derive(Debug)]
pub enum Ei {
    None,
}

impl Ei {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        cpu.enable_interrupts(true);
    }
}
