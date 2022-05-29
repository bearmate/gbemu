#![allow(non_camel_case_types)]

use std::rc::Rc;

use crate::{clock, cpu::register::Flag, MemoryBus};

use super::CpuState;

#[derive(Debug, Clone, Copy)]
pub enum Condition {
    NZ,
    Z,
    NC,
    C,
}

impl Condition {
    fn check(&self, cpu: &CpuState) -> bool {
        match self {
            Condition::NZ => !cpu.flags().get(Flag::Z),
            Condition::Z => cpu.flags().get(Flag::Z),
            Condition::NC => !cpu.flags().get(Flag::C),
            Condition::C => cpu.flags().get(Flag::C),
        }
    }
}

#[derive(Debug)]
pub enum Jp {
    NN(u16),              // jp nnnn
    HL,                   // jp HL
    F_NN(Condition, u16), // jp f, nnnn
}

impl Jp {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        match self {
            Jp::NN(address) => Self::jp(*address, cpu).await,
            Jp::HL => Self::jp_hl(cpu),
            Jp::F_NN(f, address) => {
                if f.check(&cpu) {
                    Self::jp(*address, cpu).await
                }
            }
        }
    }

    async fn jp(address: u16, cpu: Rc<CpuState>) {
        // TODO: where does the additional cycle take place?
        clock::tick().await;
        cpu.pc().write(address);
    }

    fn jp_hl(cpu: Rc<CpuState>) {
        cpu.pc().write(cpu.hl().read());
    }
}

#[derive(Debug)]
pub enum Jr {
    PCD(i8),              // jr PC+dd
    F_PCD(Condition, i8), // jr f, PC+dd
}

impl Jr {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        match self {
            Jr::PCD(offset) => Self::jr(*offset, cpu).await,
            Jr::F_PCD(f, offset) => {
                if f.check(&cpu) {
                    Self::jr(*offset, cpu).await;
                }
            }
        }
    }

    async fn jr(offset: i8, cpu: Rc<CpuState>) {
        // TODO: where does the additional cycle take place?
        clock::tick().await;
        let address = (cpu.pc().read() as i32 + offset as i32) as u16;
        cpu.pc().write(address);
    }
}

#[derive(Debug)]
pub enum Call {
    NN(u16),              // call nnnn
    F_NN(Condition, u16), // call f, nnnn
}

impl Call {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Call::NN(dst) => Self::call(*dst, cpu, bus).await,
            Call::F_NN(f, dst) => {
                if f.check(&cpu) {
                    Self::call(*dst, cpu, bus).await
                }
            }
        }
    }

    async fn call(address: u16, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        cpu.decr_sp(2);
        bus.write_u16(cpu.sp().read(), cpu.pc().read() + 1).await;

        // TODO: where does the additional cycle take place?
        clock::tick().await;

        cpu.pc().write(address);
    }
}

#[derive(Debug)]
pub enum Ret {
    None,         // ret
    F(Condition), // ret f
}

impl Ret {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Ret::None => Self::ret(cpu, bus).await,
            Ret::F(f) => Self::ret_f(*f, cpu, bus).await,
        }
    }

    async fn ret(cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let address = bus.read_u16(cpu.sp().read()).await;
        cpu.incr_sp(2);

        // TODO: where does the additional cycle take place?
        clock::tick().await;

        cpu.pc().write(address);
    }

    async fn ret_f(f: Condition, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        // TODO: for some reason this takes a cycle longer?
        clock::tick().await;

        if f.check(&cpu) {
            Self::ret(cpu, bus).await;
        }
    }
}

#[derive(Debug)]
pub enum Reti {
    None, // reti
}

impl Reti {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        Ret::ret(cpu.clone(), bus).await;
        cpu.enable_interrupts(true);
    }
}

#[derive(Debug)]
pub enum Rst {
    N(u8), // rst nn
}

impl Rst {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        match self {
            Rst::N(address) => Call::call(*address as u16, cpu, bus).await,
        }
    }
}
