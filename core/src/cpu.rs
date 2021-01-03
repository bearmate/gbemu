mod execute;
mod instructions;
mod register;

use crate::mmu::Mmu;
use instructions::Instruction;
use register::Registers;

pub struct CpuStep {
    pub cycles: u8,
    pub breakpoint_hit: bool,
}

#[derive(Debug)]
pub struct CpuError {
    pub address: u16,
    pub instruction: u16,
}

#[derive(Default)]
pub struct Cpu {
    pub registers: Registers,
    interrupts_enabled: bool,
    halted: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn disassemble(
        &mut self,
        address: u16,
        instruction_length: &mut u16,
        mmu: &mut Mmu,
    ) -> String {
        let old_pc = self.registers.pc().get();

        self.registers.pc().set(address);
        let instruction = instructions::fetch_decode(self, mmu).expect("unexpected end of memory");
        let new_pc = self.registers.pc().get();
        *instruction_length = new_pc - address;

        self.registers.pc().set(old_pc);

        instruction.to_string()
    }

    pub fn reset(&mut self) {
        self.registers.reset();
        self.interrupts_enabled = false; // TODO: enabled on reset?
        self.halted = false;
    }

    pub fn step(&mut self, mmu: &mut Mmu) -> Result<CpuStep, CpuError> {
        // TODO: check for errors instead of panic
        // TODO: check for breakpoints
        let instruction = instructions::fetch_decode(self, mmu).expect("unexpected end of memory");
        let cycles = self.execute(mmu, instruction);
        Ok(CpuStep {
            cycles,
            breakpoint_hit: false,
        })
    }

    pub fn fetch(&mut self, mmu: &Mmu) -> u8 {
        let pc = self.registers.pc().get();
        let byte = mmu.read(pc);
        self.registers.pc().set(pc + 1);
        byte
    }

    pub fn execute(&mut self, mmu: &mut Mmu, instruction: Instruction) -> u8 {
        use instructions::Mnemonic::*;

        let mut executer = execute::CpuInstructionExecuter::new(self, mmu);

        match instruction.op {
            LD => executer.load(instruction.arg1, instruction.arg2),
            LDI => executer.load_increment(instruction.arg1, instruction.arg2),
            LDD => executer.load_decrement(instruction.arg1, instruction.arg2),
            LDHL => executer.load_effective_address_hl(instruction.arg1, instruction.arg2),
            PUSH => executer.push(instruction.arg1),
            POP => executer.pop(instruction.arg1),
            ADD => executer.add(instruction.arg1, instruction.arg2),
            ADC => executer.add_carry(instruction.arg1, instruction.arg2),
            SUB => executer.subtract(instruction.arg1),
            SBC => executer.subtract_carry(instruction.arg1, instruction.arg2),
            AND => executer.and(instruction.arg1),
            XOR => executer.xor(instruction.arg1),
            OR => executer.or(instruction.arg1),
            CP => executer.compare(instruction.arg1),
            INC => executer.increment(instruction.arg1),
            DEC => executer.decrement(instruction.arg1),
            DAA => executer.decimal_adjust_a(),
            CPL => executer.complement(),
            RLCA => executer.rotate_left_carry_a(),
            RLA => executer.rotate_left_a(),
            RRCA => executer.rotate_right_carry_a(),
            RRA => executer.rotate_right_a(),
            RLC => executer.rotate_left_carry(instruction.arg1),
            RL => executer.rotate_left(instruction.arg1),
            RRC => executer.rotate_right_carry(instruction.arg1),
            RR => executer.rotate_right(instruction.arg1),
            SLA => executer.shift_left_arithmetic(instruction.arg1),
            SRA => executer.shift_right_arithmetic(instruction.arg1),
            SRL => executer.shift_right_logic(instruction.arg1),
            SWAP => executer.swap(instruction.arg1),
            BIT => executer.test_bit(instruction.arg1, instruction.arg2),
            SET => executer.set_bit(instruction.arg1, instruction.arg2),
            RES => executer.reset_bit(instruction.arg1, instruction.arg2),
            CCF => executer.complement_carry_flag(),
            SCF => executer.set_carry_flag(),
            NOP => executer.nop(),
            HALT => executer.halt(),
            STOP => executer.stop(),
            DI => executer.disable_interrupts(),
            EI => executer.enable_interrupts(),
            JP => executer.jump(instruction.arg1, instruction.arg2),
            JR => executer.jump_relative(instruction.arg1, instruction.arg2),
            CALL => executer.call(instruction.arg1, instruction.arg2),
            RET => executer.return_(instruction.arg1),
            RETI => executer.return_enable_interrupts(),
            RST => executer.restart(instruction.arg1),
        }

        instruction.cycles
    }
}
