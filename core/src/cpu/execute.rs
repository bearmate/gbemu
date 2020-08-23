use super::instructions::*;
use super::registers;
use super::Cpu;
use crate::mmu::MemoryBus;

macro_rules! unwrap {
    ($value:expr, $invariant:path) => {{
        match $value {
            $invariant(x) => x,
            _ => unreachable!(),
        }
    }};
}

fn add_u8_test_c_hc(lhs: u8, rhs: u8) -> (u8, bool, bool) {
    let lhs_lo_nibble = lhs & 0x0F;
    let rhs_lo_nibble = rhs & 0x0F;
    let lo_nibble_sum = lhs_lo_nibble + rhs_lo_nibble;
    let hc = (lo_nibble_sum & 0xF0) != 0;
    let (result, c) = lhs.overflowing_add(rhs);
    (result, c, hc)
}

fn add_u16_test_c_hc(lhs: u16, rhs: u16) -> (u16, bool, bool) {
    let lhs_lo = lhs & 0x0FFF;
    let rhs_lo = rhs & 0x0FFF;
    let lo_sum = lhs_lo + rhs_lo;
    let hc = (lo_sum & 0xF000) != 0;
    let (result, c) = lhs.overflowing_add(rhs);
    (result, c, hc)
}

fn sub_u8_test_c_hc(lhs: u8, rhs: u8) -> (u8, bool, bool) {
    let lhs_lo_nibble = lhs & 0x0F;
    let rhs_lo_nibble = rhs & 0x0F;
    let lo_nibble_diff = lhs_lo_nibble.wrapping_sub(rhs_lo_nibble);
    let not_hc = (lo_nibble_diff & 0xF0) != 0;
    let (result, not_c) = lhs.overflowing_sub(rhs);
    (result, !not_c, !not_hc)
}

pub struct CpuInstructionExecuter<'a> {
    cpu: &'a mut Cpu,
    memory: &'a mut MemoryBus,
}

impl<'a> CpuInstructionExecuter<'a> {
    pub fn new(cpu: &'a mut Cpu, bus: &'a mut MemoryBus) -> Self {
        CpuInstructionExecuter { cpu, memory: bus }
    }

    fn reg8(&mut self, reg: Register8) -> registers::Register8 {
        match reg {
            Register8::A => self.cpu.registers.a(),
            Register8::B => self.cpu.registers.b(),
            Register8::C => self.cpu.registers.c(),
            Register8::D => self.cpu.registers.d(),
            Register8::E => self.cpu.registers.e(),
            Register8::H => self.cpu.registers.h(),
            Register8::L => self.cpu.registers.l(),
        }
    }
    fn reg16(&mut self, reg: Register16) -> registers::Register16 {
        match reg {
            Register16::AF => self.cpu.registers.af(),
            Register16::BC => self.cpu.registers.bc(),
            Register16::DE => self.cpu.registers.de(),
            Register16::HL => self.cpu.registers.hl(),
            Register16::SP => self.cpu.registers.sp(),
        }
    }

    pub fn load(&mut self, arg1: Option<InstructionArgument>, arg2: Option<InstructionArgument>) {
        let dst = arg1.unwrap();
        let src = arg2.unwrap();

        match dst {
            InstructionArgument::Register8(dst) => self._load_to_reg8(dst, src),
            InstructionArgument::Register8Indirect(dst) => self._load_to_reg8_indirect(dst, src),
            InstructionArgument::Register16Indirect(dst) => self._load_to_reg16_indirect(dst, src),
            InstructionArgument::Immediate8Indirect(dst) => {
                self._load_to_immediate8_indirect(dst, src)
            }
            InstructionArgument::Immediate16Indirect(dst) => {
                self._load_to_immediate16_indirect(dst, src)
            }
            InstructionArgument::Register16(dst) => self._load_to_reg16(dst, src),
            _ => unreachable!(),
        }
    }

    fn _load_to_reg8(&mut self, dst: Register8, src: InstructionArgument) {
        match src {
            InstructionArgument::Register8(src) => {
                let val = self.reg8(src).get();
                self.reg8(dst).set(val);
            }
            InstructionArgument::Immediate8(src) => {
                self.reg8(dst).set(src);
            }
            InstructionArgument::Register8Indirect(src) => {
                let address = 0xFF00 | self.reg8(src).get() as u16;
                let val = self.memory.read_byte(address);
                self.reg8(dst).set(val);
            }
            InstructionArgument::Register16Indirect(src) => {
                let address = self.reg16(src).get();
                let val = self.memory.read_byte(address);
                self.reg8(dst).set(val);
            }
            InstructionArgument::Immediate8Indirect(src) => {
                let address = 0xFF00 | src as u16;
                let val = self.memory.read_byte(address);
                self.reg8(dst).set(val);
            }
            InstructionArgument::Immediate16Indirect(src) => {
                let address = src;
                let val = self.memory.read_byte(address);
                self.reg8(dst).set(val);
            }
            _ => unreachable!(),
        }
    }
    fn _load_to_reg16(&mut self, dst: Register16, src: InstructionArgument) {
        match src {
            InstructionArgument::Immediate16(src) => {
                let val = src;
                self.reg16(dst).set(val);
            }
            InstructionArgument::Register16(src) => {
                let val = self.reg16(src).get();
                self.reg16(dst).set(val);
            }
            _ => unreachable!(),
        }
    }
    fn _load_to_reg8_indirect(&mut self, dst: Register8, src: InstructionArgument) {
        match src {
            InstructionArgument::Register8(src) => {
                let val = self.reg8(src).get();
                let address = 0xFF00 | self.reg8(dst).get() as u16;
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }
    fn _load_to_reg16_indirect(&mut self, dst: Register16, src: InstructionArgument) {
        match src {
            InstructionArgument::Register8(src) => {
                let val = self.reg8(src).get();
                let address = self.reg16(dst).get();
                self.memory.write_byte(address, val);
            }
            InstructionArgument::Immediate8(src) => {
                let val = src;
                let address = self.reg16(dst).get();
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }
    fn _load_to_immediate8_indirect(&mut self, dst: u8, src: InstructionArgument) {
        match src {
            InstructionArgument::Register8(src) => {
                let val = self.reg8(src).get();
                let address = 0xFF00 | dst as u16;
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }
    fn _load_to_immediate16_indirect(&mut self, dst: u16, src: InstructionArgument) {
        match src {
            InstructionArgument::Register8(src) => {
                let val = self.reg8(src).get();
                let address = dst;
                self.memory.write_byte(address, val);
            }
            InstructionArgument::Register16(src) => {
                let val = self.reg16(src).get();
                let address = dst;
                let lsb = ((val & 0x00FF) >> 0) as u8;
                let msb = ((val & 0xFF00) >> 8) as u8;
                self.memory.write_byte(address, lsb);
                self.memory.write_byte(address + 1, msb);
            }
            _ => unreachable!(),
        }
    }

    pub fn load_increment(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let dst = arg1.unwrap();
        let src = arg2.unwrap();

        match dst {
            InstructionArgument::Register8(dst) => {
                let src = unwrap!(src, InstructionArgument::Register16Indirect);
                let address = self.reg16(src.clone()).get();
                let val = self.memory.read_byte(address);
                self.reg8(dst).set(val);
                self.reg16(src).set(address.wrapping_add(1));
            }
            InstructionArgument::Register16Indirect(dst) => {
                let src = unwrap!(src, InstructionArgument::Register8);
                let address = self.reg16(dst.clone()).get();
                let val = self.reg8(src).get();
                self.memory.write_byte(address, val);
                self.reg16(dst).set(address.wrapping_add(1));
            }
            _ => unreachable!(),
        }
    }

    pub fn load_decrement(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let dst = arg1.unwrap();
        let src = arg2.unwrap();

        match dst {
            InstructionArgument::Register8(dst) => {
                let src = unwrap!(src, InstructionArgument::Register16Indirect);
                let address = self.reg16(src.clone()).get();
                let val = self.memory.read_byte(address);
                self.reg8(dst).set(val);
                self.reg16(src).set(address.wrapping_sub(1));
            }
            InstructionArgument::Register16Indirect(dst) => {
                let src = unwrap!(src, InstructionArgument::Register8);
                let address = self.reg16(dst.clone()).get();
                let val = self.reg8(src).get();
                self.memory.write_byte(address, val);
                self.reg16(dst).set(address.wrapping_sub(1));
            }
            _ => unreachable!(),
        }
    }

    pub fn load_effective_address_hl(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let arg1 = arg1.unwrap();
        let arg2 = arg2.unwrap();
        let arg1 = unwrap!(arg1, InstructionArgument::Register16);
        let arg2 = unwrap!(arg2, InstructionArgument::Immediate8);

        let (val, c, hc) = add_u16_test_c_hc(self.reg16(arg1).get(), arg2 as u16);
        self.cpu.registers.hl().set(val);

        self.cpu.registers.flags().set_zero(false);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_carry(c);
        self.cpu.registers.flags().set_half_carry(hc);
    }

    pub fn push(&mut self, arg: Option<InstructionArgument>) {
        let arg = unwrap!(arg.unwrap(), InstructionArgument::Register16);
        let value = self.reg16(arg).get();
        self._push(value);
    }
    fn _push(&mut self, value: u16) {
        let lsb = ((value & 0x00FF) >> 0) as u8;
        let msb = ((value & 0xFF00) >> 8) as u8;

        let mut sp = self.cpu.registers.sp().get();
        sp -= 1;
        self.memory.write_byte(sp, lsb);
        sp -= 1;
        self.memory.write_byte(sp, msb);

        self.cpu.registers.sp().set(sp);
    }

    pub fn pop(&mut self, arg: Option<InstructionArgument>) {
        let arg = unwrap!(arg.unwrap(), InstructionArgument::Register16);
        let value = self._pop();
        self.reg16(arg).set(value);
    }
    fn _pop(&mut self) -> u16 {
        let mut sp = self.cpu.registers.sp().get();

        let msb = self.memory.read_byte(sp);
        sp += 1;
        let lsb = self.memory.read_byte(sp);
        sp += 1;

        self.cpu.registers.sp().set(sp);
        ((msb as u16) << 8) | ((lsb as u16) << 0)
    }

    pub fn add(&mut self, arg1: Option<InstructionArgument>, arg2: Option<InstructionArgument>) {
        let dst = arg1.unwrap();
        let src = arg2.unwrap();

        match dst {
            InstructionArgument::Register8(dst) => self._add8(dst, src),
            InstructionArgument::Register16(dst) => self._add16(dst, src),
            _ => unreachable!(),
        }
    }

    fn _add8(&mut self, dst: Register8, src: InstructionArgument) {
        match src {
            InstructionArgument::Register8(src) => {
                let lhs = self.reg8(dst.clone()).get();
                let rhs = self.reg8(src).get();

                let (result, c, hc) = add_u8_test_c_hc(lhs, rhs);
                self.reg8(dst).set(result);

                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_carry(c);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            InstructionArgument::Register16Indirect(src) => {
                let lhs = self.reg8(dst.clone()).get();
                let address = self.reg16(src).get();
                let rhs = self.memory.read_byte(address);

                let (result, c, hc) = add_u8_test_c_hc(lhs, rhs);
                self.reg8(dst).set(result);

                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_carry(c);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            InstructionArgument::Immediate8(src) => {
                let lhs = self.reg8(dst.clone()).get();
                let rhs = src;

                let (result, c, hc) = add_u8_test_c_hc(lhs, rhs);
                self.reg8(dst).set(result);

                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_carry(c);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            _ => unreachable!(),
        }
    }
    fn _add16(&mut self, dst: Register16, src: InstructionArgument) {
        match src {
            InstructionArgument::Register16(src) => {
                let lhs = self.reg16(dst.clone()).get();
                let rhs = self.reg16(src).get();

                let (result, c, hc) = add_u16_test_c_hc(lhs, rhs);
                self.reg16(dst).set(result);

                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_half_carry(hc);
                self.cpu.registers.flags().set_carry(c);
            }
            InstructionArgument::Immediate8(src) => {
                let lhs = self.reg16(dst.clone()).get();
                let rhs = src as u16;

                let (result, c, hc) = add_u16_test_c_hc(lhs, rhs);
                self.reg16(dst).set(result);

                self.cpu.registers.flags().set_zero(false);
                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_half_carry(hc);
                self.cpu.registers.flags().set_carry(c);
            }
            _ => unreachable!(),
        }
    }

    pub fn add_carry(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let dst = arg1.unwrap();
        let src = arg2.unwrap();

        let mut c1 = false;
        let mut hc1 = false;
        if self.cpu.registers.flags().carry() {
            self.add(Some(dst.clone()), Some(InstructionArgument::Immediate8(1)));
            c1 = self.cpu.registers.flags().carry();
            hc1 = self.cpu.registers.flags().half_carry();
        }

        self.add(Some(dst), Some(src));
        let c2 = self.cpu.registers.flags().carry();
        let hc2 = self.cpu.registers.flags().half_carry();

        self.cpu.registers.flags().set_carry(c1 || c2);
        self.cpu.registers.flags().set_half_carry(hc1 || hc2);
    }

    pub fn subtract(&mut self, arg1: Option<InstructionArgument>) {
        let lhs = self.cpu.registers.a().get();
        let rhs = arg1.unwrap();
        let rhs = match rhs {
            InstructionArgument::Register8(rhs) => self.reg8(rhs).get(),
            InstructionArgument::Immediate8(rhs) => rhs,
            InstructionArgument::Register16Indirect(rhs) => {
                let address = self.reg16(rhs).get();
                self.memory.read_byte(address)
            }
            _ => unreachable!(),
        };

        let (result, c, hc) = sub_u8_test_c_hc(lhs, rhs);
        self.cpu.registers.a().set(result);
        self.cpu.registers.flags().set_zero(result == 0);
        self.cpu.registers.flags().set_sub(true);
        self.cpu.registers.flags().set_carry(c);
        self.cpu.registers.flags().set_half_carry(hc);
    }

    pub fn subtract_carry(
        &mut self,
        _arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let src = arg2.unwrap();

        let mut c1 = false;
        let mut hc1 = false;
        if self.cpu.registers.flags().carry() {
            self.subtract(Some(InstructionArgument::Immediate8(1)));
            c1 = self.cpu.registers.flags().carry();
            hc1 = self.cpu.registers.flags().half_carry();
        }

        self.subtract(Some(src));
        let c2 = self.cpu.registers.flags().carry();
        let hc2 = self.cpu.registers.flags().half_carry();

        self.cpu.registers.flags().set_carry(c1 && c2);
        self.cpu.registers.flags().set_half_carry(hc1 && hc2);
    }

    pub fn and(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let arg = self.reg8(reg).get();
                self._and(arg);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let arg = self.memory.read_byte(address);
                self._and(arg);
            }
            InstructionArgument::Immediate8(arg) => {
                self._and(arg);
            }
            _ => unreachable!(),
        }
    }

    fn _and(&mut self, arg: u8) {
        let a = self.cpu.registers.a().get();
        let result = a & arg;
        self.cpu.registers.a().set(result);
        self.cpu.registers.flags().set_zero(result == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(true);
        self.cpu.registers.flags().set_carry(false);
    }

    pub fn xor(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let arg = self.reg8(reg).get();
                self._xor(arg);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let arg = self.memory.read_byte(address);
                self._xor(arg);
            }
            InstructionArgument::Immediate8(arg) => {
                self._xor(arg);
            }
            _ => unreachable!(),
        }
    }

    fn _xor(&mut self, arg: u8) {
        let a = self.cpu.registers.a().get();
        let result = a ^ arg;
        self.cpu.registers.a().set(result);
        self.cpu.registers.flags().set_zero(result == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(false);
    }

    pub fn or(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let arg = self.reg8(reg).get();
                self._or(arg);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let arg = self.memory.read_byte(address);
                self._or(arg);
            }
            InstructionArgument::Immediate8(arg) => {
                self._or(arg);
            }
            _ => unreachable!(),
        }
    }

    fn _or(&mut self, arg: u8) {
        let a = self.cpu.registers.a().get();
        let result = a | arg;
        self.cpu.registers.a().set(result);
        self.cpu.registers.flags().set_zero(result == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(false);
    }

    pub fn compare(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let arg = self.reg8(reg).get();
                self._compare(arg);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let arg = self.memory.read_byte(address);
                self._compare(arg);
            }
            InstructionArgument::Immediate8(arg) => {
                self._compare(arg);
            }
            _ => unreachable!(),
        }
    }

    fn _compare(&mut self, arg: u8) {
        let a = self.cpu.registers.a().get();

        let (result, c, hc) = sub_u8_test_c_hc(a, arg);

        self.cpu.registers.flags().set_zero(result == 0);
        self.cpu.registers.flags().set_sub(true);
        self.cpu.registers.flags().set_carry(c);
        self.cpu.registers.flags().set_half_carry(hc);
    }

    pub fn increment(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let val = self.reg8(reg.clone()).get();
                let (result, _, hc) = add_u8_test_c_hc(val, 1);
                self.reg8(reg).set(result);
                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg.clone()).get();
                let val = self.memory.read_byte(address);
                let (result, _, hc) = add_u8_test_c_hc(val, 1);
                self.memory.write_byte(address, result);
                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(false);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            InstructionArgument::Register16(reg) => {
                let val = self.reg16(reg.clone()).get();
                let result = val.wrapping_add(1);
                self.reg16(reg).set(result);
            }
            _ => unreachable!(),
        }
    }

    pub fn decrement(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let val = self.reg8(reg.clone()).get();
                let (result, _, hc) = sub_u8_test_c_hc(val, 1);
                self.reg8(reg).set(result);
                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(true);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg.clone()).get();
                let val = self.memory.read_byte(address);
                let (result, _, hc) = sub_u8_test_c_hc(val, 1);
                self.memory.write_byte(address, result);
                self.cpu.registers.flags().set_zero(result == 0);
                self.cpu.registers.flags().set_sub(true);
                self.cpu.registers.flags().set_half_carry(hc);
            }
            InstructionArgument::Register16(reg) => {
                let val = self.reg16(reg.clone()).get();
                let result = val.wrapping_sub(1);
                self.reg16(reg).set(result);
            }
            _ => unreachable!(),
        }
    }

    pub fn decimal_adjust_a(&mut self) {
        unimplemented!("unimplemented instruction: DAA")
    }

    pub fn complement(&mut self) {
        let val = self.cpu.registers.a().get();
        let result = val ^ 0x11;
        self.cpu.registers.a().set(result);
        self.cpu.registers.flags().set_sub(true);
        self.cpu.registers.flags().set_half_carry(true);
    }

    pub fn rotate_left_carry_a(&mut self) {
        let mut a = self.cpu.registers.a().get();
        self._rotate_left(&mut a, false);
        self.cpu.registers.a().set(a);
    }

    pub fn rotate_left_a(&mut self) {
        let mut a = self.cpu.registers.a().get();
        self._rotate_left(&mut a, true);
        self.cpu.registers.a().set(a);
    }

    pub fn rotate_right_carry_a(&mut self) {
        let mut a = self.cpu.registers.a().get();
        self._rotate_right(&mut a, false);
        self.cpu.registers.a().set(a);
    }

    pub fn rotate_right_a(&mut self) {
        let mut a = self.cpu.registers.a().get();
        self._rotate_right(&mut a, true);
        self.cpu.registers.a().set(a);
    }

    pub fn rotate_left_carry(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();
        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._rotate_left(&mut val, false);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._rotate_left(&mut val, false);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    pub fn rotate_left(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();
        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._rotate_left(&mut val, true);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._rotate_left(&mut val, true);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    pub fn rotate_right_carry(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();
        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._rotate_right(&mut val, false);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._rotate_right(&mut val, false);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    pub fn rotate_right(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();
        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._rotate_right(&mut val, true);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._rotate_right(&mut val, true);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    fn _rotate_left(&mut self, val: &mut u8, through_carry: bool) {
        let c = (*val & 0b_1000_0000) != 0;
        if through_carry {
            *val = (*val & 0b_0111_1111);
            if (self.cpu.registers.flags().carry()) {
                *val = (*val | 0b1000_0000);
            }
        }
        *val = val.rotate_left(1);
        self.cpu.registers.flags().set_zero(*val == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(c);
    }
    fn _rotate_right(&mut self, val: &mut u8, through_carry: bool) {
        let c = (*val & 0b_0000_0001) != 0;
        if through_carry {
            *val = (*val & 0b_1111_1110);
            if (self.cpu.registers.flags().carry()) {
                *val = (*val | 0b0000_0001);
            }
        }
        *val = val.rotate_right(1);
        self.cpu.registers.flags().set_zero(*val == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(c);
    }

    pub fn shift_left_arithmetic(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._shift_left(&mut val);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._shift_left(&mut val);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    pub fn shift_right_arithmetic(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._shift_right(&mut val, false);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._shift_right(&mut val, false);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    pub fn shift_right_logic(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._shift_right(&mut val, true);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._shift_right(&mut val, true);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    fn _shift_left(&mut self, arg: &mut u8) {
        let c = (*arg & 0b_1000_0000) != 0;
        *arg = *arg << 1;
        self.cpu.registers.flags().set_zero(*arg == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(c);
    }
    fn _shift_right(&mut self, arg: &mut u8, logic: bool) {
        let msb = if logic { 0 } else { *arg & 0b_1000_0000 };
        let c = (*arg & 0b_0000_0001) != 0;
        *arg = *arg >> 1;
        *arg = *arg | msb;
        self.cpu.registers.flags().set_zero(*arg == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(c);
    }

    pub fn swap(&mut self, arg: Option<InstructionArgument>) {
        let arg = arg.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._swap(&mut val);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._swap(&mut val);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    fn _swap(&mut self, arg: &mut u8) {
        let lo = *arg & 0x0F;
        let hi = *arg & 0xF0;
        *arg = (lo << 4) | (hi >> 4);
        self.cpu.registers.flags().set_zero(*arg == 0);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(false);
    }

    pub fn test_bit(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let bit = unwrap!(arg1.unwrap(), InstructionArgument::Immediate8);
        let arg = arg2.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let val = self.reg8(reg).get();
                self._test_bit(bit, val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let val = self.memory.read_byte(address);
                self._test_bit(bit, val);
            }
            _ => unreachable!(),
        }
    }

    fn _test_bit(&mut self, bit: u8, val: u8) {
        let is_set = (val & (1 << bit)) != 0;
        self.cpu.registers.flags().set_zero(!is_set);
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(true);
    }

    pub fn set_bit(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let bit = unwrap!(arg1.unwrap(), InstructionArgument::Immediate8);
        let arg = arg2.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._set_bit(bit, &mut val);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._set_bit(bit, &mut val);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    fn _set_bit(&mut self, bit: u8, val: &mut u8) {
        *val = *val | (1 << bit);
    }

    pub fn reset_bit(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let bit = unwrap!(arg1.unwrap(), InstructionArgument::Immediate8);
        let arg = arg2.unwrap();

        match arg {
            InstructionArgument::Register8(reg) => {
                let mut val = self.reg8(reg.clone()).get();
                self._reset_bit(bit, &mut val);
                self.reg8(reg).set(val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let address = self.reg16(reg).get();
                let mut val = self.memory.read_byte(address);
                self._reset_bit(bit, &mut val);
                self.memory.write_byte(address, val);
            }
            _ => unreachable!(),
        }
    }

    fn _reset_bit(&mut self, bit: u8, val: &mut u8) {
        *val = *val & ((1 << bit) ^ 0xFF);
    }

    pub fn complement_carry_flag(&mut self) {
        let c = self.cpu.registers.flags().carry();
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(!c);
    }

    pub fn set_carry_flag(&mut self) {
        self.cpu.registers.flags().set_sub(false);
        self.cpu.registers.flags().set_half_carry(false);
        self.cpu.registers.flags().set_carry(true);
    }

    pub fn nop(&mut self) {}

    pub fn halt(&mut self) {
        unimplemented!("unimplemented instruction: HALT")
    }

    pub fn stop(&mut self) {
        unimplemented!("unimplemented instruction: STOP")
    }

    pub fn disable_interrupts(&mut self) {
        self.cpu.interrupts_enabled = false;
    }

    pub fn enable_interrupts(&mut self) {
        self.cpu.interrupts_enabled = true;
    }

    pub fn jump(&mut self, arg1: Option<InstructionArgument>, arg2: Option<InstructionArgument>) {
        let arg1 = arg1.unwrap();

        match arg1 {
            InstructionArgument::Immediate16(val) => {
                self._jump_to_address(val);
            }
            InstructionArgument::Flag(flag) => {
                let val = unwrap!(arg2.unwrap(), InstructionArgument::Immediate16);
                self._jump_to_address_if(flag, val);
            }
            InstructionArgument::Register16Indirect(reg) => {
                let val = self.reg16(reg).get();
                self._jump_to_address(val);
            }
            _ => unreachable!(),
        }
    }

    fn _jump_to_address_if(&mut self, flag: Flag, address: u16) {
        match flag {
            Flag::C if self.cpu.registers.flags().carry() => self._jump_to_address(address),
            Flag::NC if !self.cpu.registers.flags().carry() => self._jump_to_address(address),
            Flag::Z if self.cpu.registers.flags().zero() => self._jump_to_address(address),
            Flag::NZ if !self.cpu.registers.flags().zero() => self._jump_to_address(address),
            _ => (),
        };
    }

    fn _jump_to_address(&mut self, address: u16) {
        self.cpu.registers.pc().set(address);
    }

    pub fn jump_relative(
        &mut self,
        arg1: Option<InstructionArgument>,
        arg2: Option<InstructionArgument>,
    ) {
        let arg = arg1.unwrap();
        match arg {
            InstructionArgument::Immediate8(val) => {
                let val: i8 = unsafe { std::mem::transmute(val) };
                let val = val as i32;
                let pc = self.cpu.registers.pc().get();
                let pc = pc as i32;
                let next = pc + val;
                let next = next as u16;
                self._jump_to_address(next);
            }
            InstructionArgument::Flag(flag) => {
                let val = unwrap!(arg2.unwrap(), InstructionArgument::Immediate8);
                let val: i8 = unsafe { std::mem::transmute(val) };
                let val = val as i32;
                let pc = self.cpu.registers.pc().get();
                let pc = pc as i32;
                let next = pc + val;
                let next = next as u16;
                self._jump_to_address_if(flag, next);
            }
            _ => unreachable!(),
        }
    }

    pub fn call(&mut self, arg1: Option<InstructionArgument>, arg2: Option<InstructionArgument>) {
        let arg1 = arg1.unwrap();

        match arg1 {
            InstructionArgument::Immediate16(val) => {
                let next_instruction = self.cpu.registers.pc().get();
                self._call(next_instruction, val);
            }
            InstructionArgument::Flag(flag) => {
                let val = unwrap!(arg2.unwrap(), InstructionArgument::Immediate16);
                let next_instruction = self.cpu.registers.pc().get();
                self._call(next_instruction, val);
            }
            _ => unreachable!(),
        }
    }

    fn _call(&mut self, next_instruction: u16, address: u16) {
        self._push(next_instruction);
        self.cpu.registers.pc().set(address);
    }

    pub fn return_(&mut self, arg1: Option<InstructionArgument>) {
        if let Some(arg) = arg1 {
            match arg {
                InstructionArgument::Flag(flag) => self._return_if(flag),
                _ => unreachable!(),
            }
        }
        else {
            self._return();
        }
    }
    fn _return_if(&mut self, flag: Flag) {
        match flag {
            Flag::C if self.cpu.registers.flags().carry() => self._return(),
            Flag::NC if !self.cpu.registers.flags().carry() => self._return(),
            Flag::Z if self.cpu.registers.flags().zero() => self._return(),
            Flag::NZ if !self.cpu.registers.flags().zero() => self._return(),
            _ => (),
        }
    }
    fn _return(&mut self) {
        let address = self._pop();
        self.cpu.registers.pc().set(address);
    }

    pub fn return_enable_interrupts(&mut self) {
        todo!()
    }
    pub fn restart(&mut self, arg1: Option<InstructionArgument>) {
        todo!()
    }
}
