// use crate::MemoryBus;

use std::{
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll},
};

use crate::MemoryBus;
use instruction::Instruction;
use register::RegisterSet;

use self::{
    fetch::Fetcher,
    register::{FlagRegister, RegName, Register16, Register8},
};

mod fetch;
mod instruction;
mod register;

pub enum CpuError {
    InvalidInstruction(u8),
}

pub enum CpuEvent {
    None,
    InstructionFinished,
}

pub type Result<T> = std::result::Result<T, CpuError>;

pub struct Cpu {
    state: Rc<CpuState>,
    executor: Pin<Box<dyn Future<Output = Result<()>>>>,
    instruction_finished: bool,
}

impl Cpu {
    pub fn new(bus: Rc<MemoryBus>) -> Cpu {
        let state = Rc::new(CpuState::default());
        let executor = Box::pin(Self::executor(state.clone(), bus));

        Cpu {
            state,
            executor,
            instruction_finished: false,
        }
    }

    pub fn state(&self) -> &CpuState {
        &self.state
    }

    pub fn tick(&mut self) -> Result<CpuEvent> {
        let mut cx = Context::from_waker(futures::task::noop_waker_ref());
        match self.executor.as_mut().poll(&mut cx) {
            Poll::Ready(Ok(_)) => panic!("Unexpected end of CPU execution"),
            Poll::Ready(Err(err)) => Err(err),
            Poll::Pending => {
                if std::mem::take(&mut self.instruction_finished) {
                    Ok(CpuEvent::InstructionFinished)
                } else {
                    Ok(CpuEvent::None)
                }
            }
        }
    }

    async fn executor(cpu: Rc<CpuState>, bus: Rc<MemoryBus>) -> Result<()> {
        loop {
            Self::step(cpu.clone(), bus.clone()).await?
        }
    }

    async fn step(cpu: Rc<CpuState>, bus: Rc<MemoryBus>) -> Result<()> {
        let (len, instruction) = Self::fetch_decode(cpu.clone(), bus.clone()).await?;
        Self::execute(instruction, cpu.clone(), bus.clone()).await;

        cpu.registers.incr_pc(len as u16);

        Ok(())
    }

    async fn fetch_decode(cpu: Rc<CpuState>, bus: Rc<MemoryBus>) -> Result<(usize, Instruction)> {
        let pc = cpu.registers.pc().read();
        let fetcher = Fetcher::new(bus, pc);
        let instruction = Instruction::fetch_decode(&fetcher).await?;
        let len = fetcher.len();
        Ok((len, instruction))
    }

    async fn execute(instruction: Instruction, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        instruction.execute(cpu, bus).await
    }
}

#[derive(Debug, Default)]
pub struct CpuState {
    registers: RegisterSet,
}

impl CpuState {
    pub fn enable_interrupts(&self, _enabled: bool) {
        todo!()
    }

    pub fn get<'a, R: RegName<'a>>(&'a self, reg: R) -> R::RegType {
        self.registers.get(reg)
    }
    pub fn flags(&self) -> FlagRegister {
        self.registers.flags()
    }

    pub fn af(&self) -> &Register16 {
        self.registers.af()
    }
    pub fn bc(&self) -> &Register16 {
        self.registers.bc()
    }
    pub fn de(&self) -> &Register16 {
        self.registers.de()
    }
    pub fn hl(&self) -> &Register16 {
        self.registers.hl()
    }
    pub fn sp(&self) -> &Register16 {
        self.registers.sp()
    }
    pub fn pc(&self) -> &Register16 {
        self.registers.pc()
    }

    pub fn a(&self) -> Register8 {
        self.registers.a()
    }
    pub fn b(&self) -> Register8 {
        self.registers.b()
    }
    pub fn c(&self) -> Register8 {
        self.registers.c()
    }
    pub fn d(&self) -> Register8 {
        self.registers.d()
    }
    pub fn e(&self) -> Register8 {
        self.registers.e()
    }
    pub fn h(&self) -> Register8 {
        self.registers.h()
    }
    pub fn l(&self) -> Register8 {
        self.registers.l()
    }

    pub fn incr_pc(&self, incr: u16) {
        self.registers.incr_pc(incr)
    }

    pub fn incr_sp(&self, incr: u16) {
        self.registers.incr_sp(incr)
    }
    pub fn decr_sp(&self, decr: u16) {
        self.registers.decr_sp(decr)
    }

    pub fn incr_hl(&self, incr: u16) {
        self.registers.incr_hl(incr)
    }
    pub fn decr_hl(&self, decr: u16) {
        self.registers.decr_hl(decr)
    }
}
