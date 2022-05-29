use std::rc::Rc;

use crate::{cpu::register::Flag, MemoryBus};

use super::{CpuState, Reg8};

#[derive(Debug)]
pub enum Rlca {
    None,
}

impl Rlca {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        let val = cpu.a().read();
        let val = rlc(val, &cpu);
        cpu.a().write(val);
    }
}

#[derive(Debug)]
pub enum Rla {
    None,
}

impl Rla {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        let val = cpu.a().read();
        let val = rl(val, &cpu);
        cpu.a().write(val);
    }
}

#[derive(Debug)]
pub enum Rrca {
    None,
}

impl Rrca {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        let val = cpu.a().read();
        let val = rrc(val, &cpu);
        cpu.a().write(val);
    }
}

#[derive(Debug)]
pub enum Rra {
    None,
}

impl Rra {
    pub async fn execute(&self, cpu: Rc<CpuState>, _: Rc<MemoryBus>) {
        let val = cpu.a().read();
        let val = rr(val, &cpu);
        cpu.a().write(val);
    }
}

#[derive(Debug)]
pub enum Rlc {
    R(Reg8), // rlc r
    HLI,     // rlc (HL)
}

impl Rlc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Rlc::R(reg) => cpu.get(*reg).read(),
            Rlc::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = rlc(val, &cpu);

        match self {
            Rlc::R(reg) => cpu.get(*reg).write(val),
            Rlc::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

#[derive(Debug)]
pub enum Rl {
    R(Reg8), // rl r
    HLI,     // rl (HL)
}

impl Rl {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Rl::R(reg) => cpu.get(*reg).read(),
            Rl::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = rl(val, &cpu);

        match self {
            Rl::R(reg) => cpu.get(*reg).write(val),
            Rl::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

#[derive(Debug)]
pub enum Rrc {
    R(Reg8), // rrc r
    HLI,     // rrc (HL)
}

impl Rrc {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Rrc::R(reg) => cpu.get(*reg).read(),
            Rrc::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = rrc(val, &cpu);

        match self {
            Rrc::R(reg) => cpu.get(*reg).write(val),
            Rrc::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

#[derive(Debug)]
pub enum Rr {
    R(Reg8), // rr r
    HLI,     // rr (HL)
}

impl Rr {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Rr::R(reg) => cpu.get(*reg).read(),
            Rr::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = rr(val, &cpu);

        match self {
            Rr::R(reg) => cpu.get(*reg).write(val),
            Rr::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

#[derive(Debug)]
pub enum Sla {
    R(Reg8), // sla r
    HLI,     // sla (HL)
}

impl Sla {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Sla::R(reg) => cpu.get(*reg).read(),
            Sla::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = sla(val, &cpu);

        match self {
            Sla::R(reg) => cpu.get(*reg).write(val),
            Sla::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

#[derive(Debug)]
pub enum Sra {
    R(Reg8), // sra r
    HLI,     // sra (HL)
}

impl Sra {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Sra::R(reg) => cpu.get(*reg).read(),
            Sra::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = sra(val, &cpu);

        match self {
            Sra::R(reg) => cpu.get(*reg).write(val),
            Sra::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

#[derive(Debug)]
pub enum Srl {
    R(Reg8), // srl r
    HLI,     // srl (HL)
}

impl Srl {
    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        let val = match self {
            Srl::R(reg) => cpu.get(*reg).read(),
            Srl::HLI => bus.read(cpu.hl().read()).await,
        };

        let val = srl(val, &cpu);

        match self {
            Srl::R(reg) => cpu.get(*reg).write(val),
            Srl::HLI => bus.write(cpu.hl().read(), val).await,
        }
    }
}

fn rlc(val: u8, cpu: &CpuState) -> u8 {
    let carry = (val & 0b_1000_0000) != 0;
    let val = val.rotate_left(1);

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}

fn rl(val: u8, cpu: &CpuState) -> u8 {
    let carry_before = cpu.flags().get(Flag::C);

    let (val, carry) = val.overflowing_shl(1);
    let val = val | carry_before as u8;

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}

fn rrc(val: u8, cpu: &CpuState) -> u8 {
    let carry = (val & 0b_0000_0001) != 0;
    let val = val.rotate_right(1);

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}

fn rr(val: u8, cpu: &CpuState) -> u8 {
    let carry_before = cpu.flags().get(Flag::C);

    let (val, carry) = val.overflowing_shr(1);
    let val = val | ((carry_before as u8) << 7);

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}

fn sla(val: u8, cpu: &CpuState) -> u8 {
    let (val, carry) = val.overflowing_shl(1);

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}

fn sra(val: u8, cpu: &CpuState) -> u8 {
    let msb = val & 0b_1000_0000;
    let (val, carry) = val.overflowing_shr(1);
    let val = val | msb;

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}

fn srl(val: u8, cpu: &CpuState) -> u8 {
    let (val, carry) = val.overflowing_shr(1);

    cpu.flags().set(Flag::C, carry);
    cpu.flags().set(Flag::H, false);
    cpu.flags().set(Flag::N, false);
    cpu.flags().set(Flag::Z, val == 0);

    val
}
