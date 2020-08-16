#![allow(unused)]

mod execute;
mod instructions;
mod registers;

use super::memory::MemoryBus;
use instructions::Instruction;
use registers::Registers;

use instructions::InstructionArgument;
use instructions::{Flag, Register16, Register8};

pub struct Cpu {
    pub registers: Registers,
    pub memory: MemoryBus,
    interrupts_enabled: bool,
    halted: bool,
}

impl Cpu {
    pub fn new(memory: MemoryBus) -> Cpu {
        let registers = Registers::initialize();
        let interrupts_enabled = true;
        let halted = false;

        Cpu {
            registers,
            memory,
            interrupts_enabled,
            halted,
        }
    }

    pub fn step<'a>(&'a mut self, bus: crate::MemoryBus<'a>) {
        unimplemented!()
    }

    pub fn _step(&mut self) -> usize {
        let instruction = instructions::fetch_decode(self).expect("unexpected end of memory");
        self.execute(instruction) as usize
    }

    pub fn fetch(&mut self) -> u8 {
        let pc = self.registers.pc().get();
        let byte = self.memory.read_byte(pc);
        self.registers.pc().set(pc + 1);
        byte
    }

    pub fn execute(&mut self, instruction: Instruction) -> u8 {
        use instructions::Mnemonic::*;

        match instruction.op {
            LD => self.load(instruction.arg1, instruction.arg2),
            LDI => self.load_increment(instruction.arg1, instruction.arg2),
            LDD => self.load_decrement(instruction.arg1, instruction.arg2),
            LDHL => self.load_effective_address_hl(instruction.arg1, instruction.arg2),
            PUSH => self.push(instruction.arg1),
            POP => self.pop(instruction.arg1),
            ADD => self.add(instruction.arg1, instruction.arg2),
            ADC => self.add_carry(instruction.arg1, instruction.arg2),
            SUB => self.subtract(instruction.arg1),
            SBC => self.subtract_carry(instruction.arg1, instruction.arg2),
            AND => self.and(instruction.arg1),
            XOR => self.xor(instruction.arg1),
            OR => self.or(instruction.arg1),
            CP => self.compare(instruction.arg1),
            INC => self.increment(instruction.arg1),
            DEC => self.decrement(instruction.arg1),
            DAA => self.decimal_adjust_a(),
            CPL => self.complement(),
            RLCA => self.rotate_left_carry_a(),
            RLA => self.rotate_left_a(),
            RRCA => self.rotate_right_carry_a(),
            RRA => self.rotate_right_a(),
            RLC => self.rotate_left_carry(instruction.arg1),
            RL => self.rotate_left(instruction.arg1),
            RRC => self.rotate_right_carry(instruction.arg1),
            RR => self.rotate_right(instruction.arg1),
            SLA => self.shift_left_arithmetic(instruction.arg1),
            SRA => self.shift_right_arithmetic(instruction.arg1),
            SRL => self.shift_right_logic(instruction.arg1),
            SWAP => self.swap(instruction.arg1),
            BIT => self.test_bit(instruction.arg1, instruction.arg2),
            SET => self.set_bit(instruction.arg1, instruction.arg2),
            RES => self.reset_bit(instruction.arg1, instruction.arg2),
            CCF => self.complement_carry_flag(),
            SCF => self.set_carry_flag(),
            NOP => self.nop(),
            HALT => self.halt(),
            STOP => self.stop(),
            DI => self.disable_interrupts(),
            EI => self.enable_interrupts(),
            JP => self.jump(instruction.arg1, instruction.arg2),
            JR => self.jump_relative(instruction.arg1, instruction.arg2),
            CALL => self.call(instruction.arg1, instruction.arg2),
            RET => self.return_(instruction.arg1),
            RETI => self.return_enable_interrupts(),
            RST => self.restart(instruction.arg1),
        }

        instruction.cycles
    }
}
