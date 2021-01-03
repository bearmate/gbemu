use super::Cpu;
use crate::mmu::Mmu;

#[derive(Clone)]
pub enum Register8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

impl Register8 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Register8::A => "a",
            Register8::B => "b",
            Register8::C => "c",
            Register8::D => "d",
            Register8::E => "e",
            Register8::H => "h",
            Register8::L => "l",
        }
    }
}

#[derive(Clone)]
pub enum Register16 {
    AF,
    BC,
    DE,
    HL,
    SP,
}

impl Register16 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Register16::AF => "af",
            Register16::BC => "bc",
            Register16::DE => "de",
            Register16::HL => "hl",
            Register16::SP => "sp",
        }
    }
}

#[derive(Clone)]
pub enum Flag {
    NZ,
    Z,
    NC,
    C,
}

impl Flag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Flag::NZ => "nz",
            Flag::Z => "z",
            Flag::NC => "nc",
            Flag::C => "c",
        }
    }
}

#[derive(Clone)]
pub enum Mnemonic {
    // load instructions
    LD,
    LDI,
    LDD,
    LDHL,
    PUSH,
    POP,

    // arithmetic and logical instructions
    ADD,
    ADC,
    SUB,
    SBC,
    AND,
    XOR,
    OR,
    CP,
    INC,
    DEC,
    DAA,
    CPL,

    // rotate and shift instructions
    RLCA,
    RLA,
    RRCA,
    RRA,
    RLC,
    RL,
    RRC,
    RR,
    SLA,
    SRA,
    SRL,
    SWAP,

    // single bit instructions
    BIT,
    SET,
    RES,

    // CPU control instructions
    CCF,
    SCF,
    NOP,
    HALT,
    STOP,
    DI,
    EI,

    // jump instructions
    JP,
    JR,
    CALL,
    RET,
    RETI,
    RST,
}

#[derive(Clone)]
pub enum InstructionArgument {
    Flag(Flag),
    Register8(Register8),
    Register8Indirect(Register8),
    Register16(Register16),
    Register16Indirect(Register16),
    Immediate8(u8),
    Immediate8Indirect(u8),
    Immediate16(u16),
    Immediate16Indirect(u16),
}

impl InstructionArgument {
    pub fn to_string(&self) -> String {
        match self {
            InstructionArgument::Flag(flag) => flag.as_str().to_string(),
            InstructionArgument::Register8(reg) => reg.as_str().to_string(),
            InstructionArgument::Register8Indirect(reg) => format!("[{}]", reg.as_str()),
            InstructionArgument::Register16(reg) => reg.as_str().to_string(),
            InstructionArgument::Register16Indirect(reg) => format!("[{}]", reg.as_str()),
            InstructionArgument::Immediate8(val) => format!("${:02X}", val),
            InstructionArgument::Immediate16(val) => format!("${}", Self::format_address(*val)),
            InstructionArgument::Immediate8Indirect(val) => format!("[${:02X}]", val),
            InstructionArgument::Immediate16Indirect(val) => {
                format!("[${}]", Self::format_address(*val))
            }
        }
    }

    fn format_address(address: u16) -> String {
        match address {
            0xFF40 => "lcdc".to_string(),
            0xFF41 => "stat".to_string(),
            0xFF42 => "scy".to_string(),
            0xFF43 => "scx".to_string(),
            0xFF44 => "ly".to_string(),
            0xFF45 => "lyc".to_string(),
            0xFF4A => "wy".to_string(),
            0xFF4B => "wx".to_string(),
            0xFF47 => "bgp".to_string(),
            0xFF48 => "obp0".to_string(),
            0xFF49 => "obp1".to_string(),
            0xFF46 => "dma".to_string(),
            0xFF10 => "nr10".to_string(),
            0xFF11 => "nr11".to_string(),
            0xFF12 => "nr12".to_string(),
            0xFF13 => "nr13".to_string(),
            0xFF14 => "nr14".to_string(),
            0xFF16 => "nr21".to_string(),
            0xFF17 => "nr22".to_string(),
            0xFF18 => "nr23".to_string(),
            0xFF19 => "nr24".to_string(),
            0xFF1A => "nr30".to_string(),
            0xFF1B => "nr31".to_string(),
            0xFF1C => "nr32".to_string(),
            0xFF1D => "nr33".to_string(),
            0xFF1E => "nr34".to_string(),
            0xFF20 => "nr41".to_string(),
            0xFF21 => "nr42".to_string(),
            0xFF22 => "nr43".to_string(),
            0xFF23 => "nr44".to_string(),
            0xFF24 => "nr50".to_string(),
            0xFF25 => "nr51".to_string(),
            0xFF26 => "nr52".to_string(),
            0xFF00 => "joyp".to_string(),
            0xFF01 => "sb".to_string(),
            0xFF02 => "sc".to_string(),
            0xFF04 => "div".to_string(),
            0xFF05 => "tima".to_string(),
            0xFF06 => "tma".to_string(),
            0xFF07 => "tac".to_string(),
            0xFFFF => "ie".to_string(),
            0xFF0F => "if".to_string(),
            address => format!("{:04X}", address),
        }
    }
}

pub struct Instruction {
    pub cycles: u8,
    pub op: Mnemonic,
    pub arg1: Option<InstructionArgument>,
    pub arg2: Option<InstructionArgument>,
    pub name: &'static str,
}

impl Instruction {
    pub fn to_string(&self) -> String {
        let op = match &self.op {
            Mnemonic::LD => "ld",
            Mnemonic::LDI => "ldi",
            Mnemonic::LDD => "ldd",
            Mnemonic::LDHL => "ldhl",
            Mnemonic::PUSH => "push",
            Mnemonic::POP => "pop",
            Mnemonic::ADD => "add",
            Mnemonic::ADC => "adc",
            Mnemonic::SUB => "sub",
            Mnemonic::SBC => "sbc",
            Mnemonic::AND => "and",
            Mnemonic::XOR => "xor",
            Mnemonic::OR => "or",
            Mnemonic::CP => "cp",
            Mnemonic::INC => "inc",
            Mnemonic::DEC => "dec",
            Mnemonic::DAA => "daa",
            Mnemonic::CPL => "cpl",
            Mnemonic::RLCA => "rlca",
            Mnemonic::RLA => "rla",
            Mnemonic::RRCA => "rrca",
            Mnemonic::RRA => "rra",
            Mnemonic::RLC => "rlc",
            Mnemonic::RL => "rl",
            Mnemonic::RRC => "rrc",
            Mnemonic::RR => "rr",
            Mnemonic::SLA => "sla",
            Mnemonic::SRA => "sra",
            Mnemonic::SRL => "srl",
            Mnemonic::SWAP => "swap",
            Mnemonic::BIT => "bit",
            Mnemonic::SET => "set",
            Mnemonic::RES => "res",
            Mnemonic::CCF => "ccf",
            Mnemonic::SCF => "scf",
            Mnemonic::NOP => "nop",
            Mnemonic::HALT => "halt",
            Mnemonic::STOP => "stop",
            Mnemonic::DI => "di",
            Mnemonic::EI => "ei",
            Mnemonic::JP => "jp",
            Mnemonic::JR => "jr",
            Mnemonic::CALL => "call",
            Mnemonic::RET => "ret",
            Mnemonic::RETI => "reti",
            Mnemonic::RST => "rst",
        };

        let mut string = format!("{:>4}", op.to_uppercase());

        if let Some(arg) = &self.arg1 {
            string.push(' ');
            string.push_str(&format!("{:>6}", arg.to_string()));
        }
        if let Some(arg) = &self.arg2 {
            string.push(',');
            string.push_str(&format!("{:>6}", arg.to_string()));
        }

        string
    }
}

fn combine_bytes(ls: u8, ms: u8) -> u16 {
    ((ms as u16) << 8) | (ls as u16)
}

pub fn fetch_decode<'a>(cpu: &mut Cpu, mmu: &Mmu) -> Option<Instruction> {
    let mut next_byte = || cpu.fetch(&mmu);
    let byte = next_byte();

    // macro allows to write syntax similar to regular assembler for the system
    // differences: $FF00+X has to be written as 0xFF00+X, flags have to be contained in [],
    //              opcodes need to be uppercase...
    macro_rules! gbasm {
        ($cycles:literal: $mnemonic:ident) => {
            Instruction {
                cycles: $cycles,
                op: Mnemonic::$mnemonic,
                arg1: None,
                arg2: None,
                name: stringify!($mnemonic),
            }
        };
        ($cycles:literal: $mnemonic:ident $arg:ident) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $arg)),
                    arg2: None,
                    name: stringify!($mnemonic $arg),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident ($arg:ident)) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: ($arg))),
                    arg2: None,
                    name: stringify!($mnemonic ($arg)),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident [$arg:ident]) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: [$arg])),
                    arg2: None,
                    name: stringify!($mnemonic [$arg]),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident $value:literal) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $value)),
                    arg2: None,
                    name: stringify!($mnemonic $value),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident $value:literal,$arg:ident) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $value)),
                    arg2: Some(gbasm!(@arg: $arg)),
                    name: stringify!($mnemonic $value,$arg),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident $value:literal,($arg:ident)) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $value)),
                    arg2: Some(gbasm!(@arg: ($arg))),
                    name: stringify!($mnemonic $value,($arg)),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident $arg1:ident, $arg2:ident) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $arg1)),
                    arg2: Some(gbasm!(@arg: $arg2)),
                    name: stringify!($mnemonic $arg1,$arg2)
                }
            }
        };
        ($cycles:literal: $mnemonic:ident $arg1:ident, ($arg2:ident)) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $arg1)),
                    arg2: Some(gbasm!(@arg: ($arg2))),
                    name: stringify!($mnemonic $arg1,($arg2))
                }
            }
        };
        ($cycles:literal: $mnemonic:ident ($arg1:ident), $arg2:ident) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: ($arg1))),
                    arg2: Some(gbasm!(@arg: $arg2)),
                    name: stringify!($mnemonic ($arg1),$arg2)
                }
            }
        };
        ($cycles:literal: $mnemonic:ident $arg1:ident, (0xFF00+$arg2:ident)) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: $arg1)),
                    arg2: Some(gbasm!(@arg: (0xFF00+$arg2))),
                    name: stringify!($mnemonic $arg1,(0xFF00+$arg2)),
                }
            }
        };
        ($cycles:literal: $mnemonic:ident (0xFF00+$arg1:ident), $arg2:ident) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: (0xFF00+$arg1))),
                    arg2: Some(gbasm!(@arg: $arg2)),
                    name: stringify!($mnemonic (0xFF00+$arg1),$arg2)
                }
            }
        };
        ($cycles:literal: $mnemonic:ident [$arg1:ident], $arg2:ident) => {
            {
                Instruction {
                    cycles: $cycles,
                    op: Mnemonic::$mnemonic,
                    arg1: Some(gbasm!(@arg: [$arg1])),
                    arg2: Some(gbasm!(@arg: $arg2)),
                    name: stringify!($mnemonic [$arg1],$arg2)
                }
            }
        };

        (@arg: [$flag:ident]) => {
            InstructionArgument::Flag(gbasm!(@val flag:$flag))
        };
        (@arg: (nn)) => {
            InstructionArgument::Immediate16Indirect(gbasm!(@val nn))
        };
        (@arg: n) => {
            InstructionArgument::Immediate8(gbasm!(@val n))
        };
        (@arg: nn) => {
            InstructionArgument::Immediate16(gbasm!(@val nn))
        };
        (@arg: (0xFF00+n)) => {
            InstructionArgument::Immediate8Indirect(gbasm!(@val n))
        };
        (@arg: (0xFF00+$reg8:ident)) => {
            InstructionArgument::Register8Indirect(gbasm!(@val reg8:$reg8))
        };
        (@arg: ($reg:ident)) => {
            InstructionArgument::Register16Indirect(gbasm!(@val reg16:$reg))
        };
        (@arg: BC) => {
            InstructionArgument::Register16(gbasm!(@val reg16:BC))
        };
        (@arg: DE) => {
            InstructionArgument::Register16(gbasm!(@val reg16:DE))
        };
        (@arg: HL) => {
            InstructionArgument::Register16(gbasm!(@val reg16:HL))
        };
        (@arg: AF) => {
            InstructionArgument::Register16(gbasm!(@val reg16:AF))
        };
        (@arg: SP) => {
            InstructionArgument::Register16(gbasm!(@val reg16:SP))
        };
        (@arg: A) => {
            InstructionArgument::Register8(gbasm!(@val reg8:A))
        };
        (@arg: B) => {
            InstructionArgument::Register8(gbasm!(@val reg8:B))
        };
        (@arg: C) => {
            InstructionArgument::Register8(gbasm!(@val reg8:C))
        };
        (@arg: D) => {
            InstructionArgument::Register8(gbasm!(@val reg8:D))
        };
        (@arg: E) => {
            InstructionArgument::Register8(gbasm!(@val reg8:E))
        };
        (@arg: F) => {
            InstructionArgument::Register8(gbasm!(@val reg8:F))
        };
        (@arg: H) => {
            InstructionArgument::Register8(gbasm!(@val reg8:H))
        };
        (@arg: L) => {
            InstructionArgument::Register8(gbasm!(@val reg8:L))
        };
        (@arg: $value:literal) => {
            InstructionArgument::Immediate8($value)
        };

        (@val n) => {
            next_byte()
        };
        (@val nn) => {
            combine_bytes(next_byte(), next_byte())
        };
        (@val reg16:$name:ident) => {
            Register16::$name
        };
        (@val reg8:$name:ident) => {
            Register8::$name
        };
        (@val flag:$name:ident) => {
            Flag::$name
        };

    }

    let instruction = match byte {
        // 8bit loads
        0x02 => gbasm! { 08: LD (BC),A },
        0x06 => gbasm! { 08: LD B,n },
        0x0E => gbasm! { 08: LD C,n },
        0x0A => gbasm! { 08: LD A,(BC) },
        0x12 => gbasm! { 08: LD (DE),A },
        0x16 => gbasm! { 08: LD D,n },
        0x1A => gbasm! { 08: LD A,(DE) },
        0x1E => gbasm! { 08: LD E,n },
        0x22 => gbasm! { 08: LDI (HL),A },
        0x26 => gbasm! { 08: LD H,n },
        0x2A => gbasm! { 08: LDI A,(HL) },
        0x2E => gbasm! { 08: LD L,n },
        0x32 => gbasm! { 08: LDD (HL),A },
        0x36 => gbasm! { 12: LD (HL),n },
        0x3A => gbasm! { 08: LDD A,(HL) },
        0x3E => gbasm! { 08: LD A,n },
        0x40 => gbasm! { 04: LD B,B },
        0x41 => gbasm! { 04: LD B,C },
        0x42 => gbasm! { 04: LD B,D },
        0x43 => gbasm! { 04: LD B,E },
        0x44 => gbasm! { 04: LD B,H },
        0x45 => gbasm! { 04: LD B,L },
        0x46 => gbasm! { 08: LD B,(HL) },
        0x47 => gbasm! { 04: LD B,A },
        0x48 => gbasm! { 04: LD C,B },
        0x49 => gbasm! { 04: LD C,C },
        0x4A => gbasm! { 04: LD C,D },
        0x4B => gbasm! { 04: LD C,E },
        0x4C => gbasm! { 04: LD C,H },
        0x4D => gbasm! { 04: LD C,L },
        0x4E => gbasm! { 08: LD C,(HL) },
        0x4F => gbasm! { 04: LD C,A },
        0x50 => gbasm! { 04: LD D,B },
        0x51 => gbasm! { 04: LD D,C },
        0x52 => gbasm! { 04: LD D,D },
        0x53 => gbasm! { 04: LD D,E },
        0x54 => gbasm! { 04: LD D,H },
        0x55 => gbasm! { 04: LD D,L },
        0x56 => gbasm! { 08: LD D,(HL) },
        0x57 => gbasm! { 04: LD D,A },
        0x58 => gbasm! { 04: LD E,B },
        0x59 => gbasm! { 04: LD E,C },
        0x5A => gbasm! { 04: LD E,D },
        0x5B => gbasm! { 04: LD E,E },
        0x5C => gbasm! { 04: LD E,H },
        0x5D => gbasm! { 04: LD E,L },
        0x5E => gbasm! { 08: LD E,(HL) },
        0x5F => gbasm! { 04: LD E,A },
        0x60 => gbasm! { 04: LD H,B },
        0x61 => gbasm! { 04: LD H,C },
        0x62 => gbasm! { 04: LD H,D },
        0x63 => gbasm! { 04: LD H,E },
        0x64 => gbasm! { 04: LD H,H },
        0x65 => gbasm! { 04: LD H,L },
        0x66 => gbasm! { 08: LD H,(HL) },
        0x67 => gbasm! { 04: LD H,A },
        0x68 => gbasm! { 04: LD L,B },
        0x69 => gbasm! { 04: LD L,C },
        0x6A => gbasm! { 04: LD L,D },
        0x6B => gbasm! { 04: LD L,E },
        0x6C => gbasm! { 04: LD L,H },
        0x6D => gbasm! { 04: LD L,L },
        0x6E => gbasm! { 08: LD L,(HL) },
        0x6F => gbasm! { 04: LD L,A },
        0x70 => gbasm! { 08: LD (HL),B },
        0x71 => gbasm! { 08: LD (HL),C },
        0x72 => gbasm! { 08: LD (HL),D },
        0x73 => gbasm! { 08: LD (HL),E },
        0x74 => gbasm! { 08: LD (HL),H },
        0x75 => gbasm! { 08: LD (HL),L },
        0x77 => gbasm! { 08: LD (HL),A },
        0x78 => gbasm! { 04: LD A,B },
        0x79 => gbasm! { 04: LD A,C },
        0x7A => gbasm! { 04: LD A,D },
        0x7B => gbasm! { 04: LD A,E },
        0x7C => gbasm! { 04: LD A,H },
        0x7D => gbasm! { 04: LD A,L },
        0x7E => gbasm! { 08: LD A,(HL) },
        0x7F => gbasm! { 04: LD A,A },
        0xE0 => gbasm! { 12: LD (0xFF00+n),A },
        0xE2 => gbasm! { 08: LD (0xFF00+C),A },
        0xEA => gbasm! { 16: LD (nn),A },
        0xF0 => gbasm! { 12: LD A,(0xFF00+n) },
        0xF2 => gbasm! { 08: LD A,(0xFF00+C) },
        0xFA => gbasm! { 16: LD A,(nn) },

        // 16bit loads
        0x01 => gbasm! { 12: LD BC,nn },
        0x08 => gbasm! { 20: LD (nn),SP },
        0x11 => gbasm! { 12: LD DE,nn },
        0x21 => gbasm! { 12: LD HL,nn },
        0x31 => gbasm! { 12: LD SP,nn },
        0xC1 => gbasm! { 12: POP BC },
        0xC5 => gbasm! { 16: PUSH BC },
        0xD1 => gbasm! { 12: POP DE },
        0xD5 => gbasm! { 16: PUSH DE },
        0xE1 => gbasm! { 12: POP HL },
        0xE5 => gbasm! { 16: PUSH HL },
        0xF1 => gbasm! { 12: POP AF },
        0xF5 => gbasm! { 16: PUSH AF },
        0xF8 => gbasm! { 12: LDHL SP,n },
        0xF9 => gbasm! { 08: LD SP,HL },

        // 8bit ALU
        0x04 => gbasm! { 04: INC B },
        0x05 => gbasm! { 04: DEC B },
        0x0C => gbasm! { 04: INC C },
        0x0D => gbasm! { 04: DEC C },
        0x14 => gbasm! { 04: INC D },
        0x15 => gbasm! { 04: DEC D },
        0x1C => gbasm! { 04: INC E },
        0x1D => gbasm! { 04: DEC E },
        0x24 => gbasm! { 04: INC H },
        0x25 => gbasm! { 04: DEC H },
        0x2C => gbasm! { 04: INC L },
        0x2D => gbasm! { 04: DEC L },
        0x34 => gbasm! { 12: INC (HL) },
        0x35 => gbasm! { 12: DEC (HL) },
        0x3C => gbasm! { 04: INC A },
        0x3D => gbasm! { 04: DEC A },
        0x80 => gbasm! { 04: ADD A,B },
        0x81 => gbasm! { 04: ADD A,C },
        0x82 => gbasm! { 04: ADD A,D },
        0x83 => gbasm! { 04: ADD A,E },
        0x84 => gbasm! { 04: ADD A,H },
        0x85 => gbasm! { 04: ADD A,L },
        0x86 => gbasm! { 08: ADD A,(HL) },
        0x87 => gbasm! { 04: ADD A,A },
        0x88 => gbasm! { 04: ADC A,B },
        0x89 => gbasm! { 04: ADC A,C },
        0x8A => gbasm! { 04: ADC A,D },
        0x8B => gbasm! { 04: ADC A,E },
        0x8C => gbasm! { 04: ADC A,H },
        0x8D => gbasm! { 04: ADC A,L },
        0x8E => gbasm! { 08: ADC A,(HL) },
        0x8F => gbasm! { 04: ADC A,A },
        0x90 => gbasm! { 04: SUB B },
        0x91 => gbasm! { 04: SUB C },
        0x92 => gbasm! { 04: SUB D },
        0x93 => gbasm! { 04: SUB E },
        0x94 => gbasm! { 04: SUB H },
        0x95 => gbasm! { 04: SUB L },
        0x96 => gbasm! { 08: SUB (HL) },
        0x97 => gbasm! { 04: SUB A },
        0x98 => gbasm! { 04: SBC A,B },
        0x99 => gbasm! { 04: SBC A,C },
        0x9A => gbasm! { 04: SBC A,D },
        0x9B => gbasm! { 04: SBC A,E },
        0x9C => gbasm! { 04: SBC A,H },
        0x9D => gbasm! { 04: SBC A,L },
        0x9E => gbasm! { 08: SBC A,(HL) },
        0x9F => gbasm! { 04: SBC A,A },
        0xA0 => gbasm! { 04: AND B },
        0xA1 => gbasm! { 04: AND C },
        0xA2 => gbasm! { 04: AND D },
        0xA3 => gbasm! { 04: AND E },
        0xA4 => gbasm! { 04: AND H },
        0xA5 => gbasm! { 04: AND L },
        0xA6 => gbasm! { 08: AND (HL) },
        0xA7 => gbasm! { 04: AND A },
        0xA8 => gbasm! { 04: XOR B },
        0xA9 => gbasm! { 04: XOR C },
        0xAA => gbasm! { 04: XOR D },
        0xAB => gbasm! { 04: XOR E },
        0xAC => gbasm! { 04: XOR H },
        0xAD => gbasm! { 04: XOR L },
        0xAE => gbasm! { 08: XOR (HL) },
        0xAF => gbasm! { 04: XOR A },
        0xB0 => gbasm! { 04: OR B },
        0xB1 => gbasm! { 04: OR C },
        0xB2 => gbasm! { 04: OR D },
        0xB3 => gbasm! { 04: OR E },
        0xB4 => gbasm! { 04: OR H },
        0xB5 => gbasm! { 04: OR L },
        0xB6 => gbasm! { 08: OR (HL) },
        0xB7 => gbasm! { 04: OR A },
        0xB8 => gbasm! { 04: CP B },
        0xB9 => gbasm! { 04: CP C },
        0xBA => gbasm! { 04: CP D },
        0xBB => gbasm! { 04: CP E },
        0xBC => gbasm! { 04: CP H },
        0xBD => gbasm! { 04: CP L },
        0xBE => gbasm! { 08: CP (HL) },
        0xBF => gbasm! { 04: CP A },
        0xC6 => gbasm! { 08: ADD A,n },
        0xCE => gbasm! { 08: ADC A,n },
        0xD6 => gbasm! { 08: SUB n },
        0xDE => gbasm! { 08: SBC A,n }, // TODO: opcode ???, cycles: ?
        0xE6 => gbasm! { 08: AND n },
        0xEE => gbasm! { 08: XOR n },
        0xF6 => gbasm! { 08: OR n },
        0xFE => gbasm! { 08: CP n },

        // 16bit ALU
        0x03 => gbasm! { 08: INC BC },
        0x09 => gbasm! { 08: ADD HL,BC },
        0x0B => gbasm! { 08: DEC BC },
        0x13 => gbasm! { 08: INC DE },
        0x19 => gbasm! { 08: ADD HL,DE },
        0x1B => gbasm! { 08: DEC DE },
        0x23 => gbasm! { 08: INC HL },
        0x29 => gbasm! { 08: ADD HL,HL },
        0x2B => gbasm! { 08: DEC HL },
        0x33 => gbasm! { 08: INC SP },
        0x39 => gbasm! { 08: ADD HL,SP },
        0x3B => gbasm! { 08: DEC SP },
        0xE8 => gbasm! { 16: ADD SP,n },

        // Miscellaneous
        0x00 => gbasm! { 04: NOP },
        0x07 => gbasm! { 04: RLCA },
        0x0F => gbasm! { 04: RRCA },
        0x10 if next_byte() == 0x00 => gbasm! { 4: STOP },
        0x17 => gbasm! { 04: RLA },
        0x18 => gbasm! { 08: JR n },
        0x1F => gbasm! { 04: RRA },
        0x20 => gbasm! { 08: JR [NZ],n },
        0x27 => gbasm! { 04: DAA },
        0x28 => gbasm! { 08: JR [Z],n },
        0x2F => gbasm! { 04: CPL },
        0x30 => gbasm! { 08: JR [NC],n },
        0x37 => gbasm! { 04: SCF },
        0x38 => gbasm! { 08: JR [C],n },
        0x3F => gbasm! { 04: CCF },
        0x76 => gbasm! { 04: HALT },
        0xC0 => gbasm! { 08: RET [NZ] },
        0xC2 => gbasm! { 12: JP [NZ],nn },
        0xC3 => gbasm! { 12: JP nn },
        0xC4 => gbasm! { 12: CALL [NZ],nn },
        0xC7 => gbasm! { 32: RST 0x00 },
        0xC8 => gbasm! { 08: RET [Z] },
        0xC9 => gbasm! { 08: RET },
        0xCA => gbasm! { 12: JP [Z],nn },
        0xCC => gbasm! { 12: CALL [Z],nn },
        0xCD => gbasm! { 12: CALL nn },
        0xCF => gbasm! { 32: RST 0x08 },
        0xD0 => gbasm! { 08: RET [NC] },
        0xD2 => gbasm! { 12: JP [NC],nn },
        0xD4 => gbasm! { 12: CALL [NC],nn },
        0xD7 => gbasm! { 32: RST 0x10 },
        0xD8 => gbasm! { 08: RET [C] },
        0xD9 => gbasm! { 08: RETI },
        0xDA => gbasm! { 12: JP [C],nn },
        0xDC => gbasm! { 12: CALL [C],nn },
        0xDF => gbasm! { 32: RST 0x18 },
        0xE7 => gbasm! { 32: RST 0x20 },
        0xE9 => gbasm! { 04: JP (HL) },
        0xEF => gbasm! { 32: RST 0x28 },
        0xF3 => gbasm! { 04: DI },
        0xF7 => gbasm! { 32: RST 0x30 },
        0xFB => gbasm! { 04: EI },
        0xFF => gbasm! { 32: RST 0x38 },

        // Prefixed instructions
        0xCB => match next_byte() {
            0x00 => gbasm! { 08: RLC B },
            0x01 => gbasm! { 08: RLC C },
            0x02 => gbasm! { 08: RLC D },
            0x03 => gbasm! { 08: RLC E },
            0x04 => gbasm! { 08: RLC H },
            0x05 => gbasm! { 08: RLC L },
            0x06 => gbasm! { 16: RLC (HL) },
            0x07 => gbasm! { 08: RLC A },
            0x08 => gbasm! { 08: RRC B },
            0x09 => gbasm! { 08: RRC C },
            0x0A => gbasm! { 08: RRC D },
            0x0B => gbasm! { 08: RRC E },
            0x0C => gbasm! { 08: RRC H },
            0x0D => gbasm! { 08: RRC L },
            0x0E => gbasm! { 16: RRC (HL) },
            0x0F => gbasm! { 08: RRC A },
            0x10 => gbasm! { 08: RL B },
            0x11 => gbasm! { 08: RL C },
            0x12 => gbasm! { 08: RL D },
            0x13 => gbasm! { 08: RL E },
            0x14 => gbasm! { 08: RL H },
            0x15 => gbasm! { 08: RL L },
            0x16 => gbasm! { 16: RL (HL) },
            0x17 => gbasm! { 08: RL A },
            0x18 => gbasm! { 08: RR B },
            0x19 => gbasm! { 08: RR C },
            0x1A => gbasm! { 08: RR D },
            0x1B => gbasm! { 08: RR E },
            0x1C => gbasm! { 08: RR H },
            0x1D => gbasm! { 08: RR L },
            0x1E => gbasm! { 16: RR (HL) },
            0x1F => gbasm! { 08: RR A },
            0x20 => gbasm! { 08: SLA B },
            0x21 => gbasm! { 08: SLA C },
            0x22 => gbasm! { 08: SLA D },
            0x23 => gbasm! { 08: SLA E },
            0x24 => gbasm! { 08: SLA H },
            0x25 => gbasm! { 08: SLA L },
            0x26 => gbasm! { 16: SLA (HL) },
            0x27 => gbasm! { 08: SLA A },
            0x28 => gbasm! { 08: SRA B },
            0x29 => gbasm! { 08: SRA C },
            0x2A => gbasm! { 08: SRA D },
            0x2B => gbasm! { 08: SRA E },
            0x2C => gbasm! { 08: SRA H },
            0x2D => gbasm! { 08: SRA L },
            0x2E => gbasm! { 16: SRA (HL) },
            0x2F => gbasm! { 08: SRA A },
            0x30 => gbasm! { 08: SWAP B },
            0x31 => gbasm! { 08: SWAP C },
            0x32 => gbasm! { 08: SWAP D },
            0x33 => gbasm! { 08: SWAP E },
            0x34 => gbasm! { 08: SWAP H },
            0x35 => gbasm! { 08: SWAP L },
            0x36 => gbasm! { 16: SWAP (HL) },
            0x37 => gbasm! { 08: SWAP A },
            0x38 => gbasm! { 08: SRL B },
            0x39 => gbasm! { 08: SRL C },
            0x3A => gbasm! { 08: SRL D },
            0x3B => gbasm! { 08: SRL E },
            0x3C => gbasm! { 08: SRL H },
            0x3D => gbasm! { 08: SRL L },
            0x3E => gbasm! { 16: SRL (HL) },
            0x3F => gbasm! { 08: SRL A },
            0x40 => gbasm! { 08: BIT 0,B },
            0x41 => gbasm! { 08: BIT 0,C},
            0x42 => gbasm! { 08: BIT 0,D },
            0x43 => gbasm! { 08: BIT 0,E },
            0x44 => gbasm! { 08: BIT 0,H },
            0x45 => gbasm! { 08: BIT 0,L },
            0x46 => gbasm! { 16: BIT 0,(HL) },
            0x47 => gbasm! { 08: BIT 0,A },
            0x48 => gbasm! { 08: BIT 1,B },
            0x49 => gbasm! { 08: BIT 1,C},
            0x4A => gbasm! { 08: BIT 1,D },
            0x4B => gbasm! { 08: BIT 1,E },
            0x4C => gbasm! { 08: BIT 1,H },
            0x4D => gbasm! { 08: BIT 1,L },
            0x4E => gbasm! { 16: BIT 1,(HL) },
            0x4F => gbasm! { 08: BIT 1,A },
            0x50 => gbasm! { 08: BIT 2,B },
            0x51 => gbasm! { 08: BIT 2,C},
            0x52 => gbasm! { 08: BIT 2,D },
            0x53 => gbasm! { 08: BIT 2,E },
            0x54 => gbasm! { 08: BIT 2,H },
            0x55 => gbasm! { 08: BIT 2,L },
            0x56 => gbasm! { 16: BIT 2,(HL) },
            0x57 => gbasm! { 08: BIT 2,A },
            0x58 => gbasm! { 08: BIT 3,B },
            0x59 => gbasm! { 08: BIT 3,C},
            0x5A => gbasm! { 08: BIT 3,D },
            0x5B => gbasm! { 08: BIT 3,E },
            0x5C => gbasm! { 08: BIT 3,H },
            0x5D => gbasm! { 08: BIT 3,L },
            0x5E => gbasm! { 16: BIT 3,(HL) },
            0x5F => gbasm! { 08: BIT 3,A },
            0x60 => gbasm! { 08: BIT 4,B },
            0x61 => gbasm! { 08: BIT 4,C},
            0x62 => gbasm! { 08: BIT 4,D },
            0x63 => gbasm! { 08: BIT 4,E },
            0x64 => gbasm! { 08: BIT 4,H },
            0x65 => gbasm! { 08: BIT 4,L },
            0x66 => gbasm! { 16: BIT 4,(HL) },
            0x67 => gbasm! { 08: BIT 4,A },
            0x68 => gbasm! { 08: BIT 5,B },
            0x69 => gbasm! { 08: BIT 5,C},
            0x6A => gbasm! { 08: BIT 5,D },
            0x6B => gbasm! { 08: BIT 5,E },
            0x6C => gbasm! { 08: BIT 5,H },
            0x6D => gbasm! { 08: BIT 5,L },
            0x6E => gbasm! { 16: BIT 5,(HL) },
            0x6F => gbasm! { 08: BIT 5,A },
            0x70 => gbasm! { 08: BIT 6,B },
            0x71 => gbasm! { 08: BIT 6,C},
            0x72 => gbasm! { 08: BIT 6,D },
            0x73 => gbasm! { 08: BIT 6,E },
            0x74 => gbasm! { 08: BIT 6,H },
            0x75 => gbasm! { 08: BIT 6,L },
            0x76 => gbasm! { 16: BIT 6,(HL) },
            0x77 => gbasm! { 08: BIT 6,A },
            0x78 => gbasm! { 08: BIT 7,B },
            0x79 => gbasm! { 08: BIT 7,C},
            0x7A => gbasm! { 08: BIT 7,D },
            0x7B => gbasm! { 08: BIT 7,E },
            0x7C => gbasm! { 08: BIT 7,H },
            0x7D => gbasm! { 08: BIT 7,L },
            0x7E => gbasm! { 16: BIT 7,(HL) },
            0x7F => gbasm! { 08: BIT 7,A },
            0x80 => gbasm! { 08: RES 0,B },
            0x81 => gbasm! { 08: RES 0,C },
            0x82 => gbasm! { 08: RES 0,D },
            0x83 => gbasm! { 08: RES 0,E },
            0x84 => gbasm! { 08: RES 0,H },
            0x85 => gbasm! { 08: RES 0,L },
            0x86 => gbasm! { 16: RES 0,(HL) },
            0x87 => gbasm! { 08: RES 0,A },
            0x88 => gbasm! { 08: RES 1,B },
            0x89 => gbasm! { 08: RES 1,C },
            0x8A => gbasm! { 08: RES 1,D },
            0x8B => gbasm! { 08: RES 1,E },
            0x8C => gbasm! { 08: RES 1,H },
            0x8D => gbasm! { 08: RES 1,L },
            0x8E => gbasm! { 16: RES 1,(HL) },
            0x8F => gbasm! { 08: RES 1,A },
            0x90 => gbasm! { 08: RES 2,B },
            0x91 => gbasm! { 08: RES 2,C },
            0x92 => gbasm! { 08: RES 2,D },
            0x93 => gbasm! { 08: RES 2,E },
            0x94 => gbasm! { 08: RES 2,H },
            0x95 => gbasm! { 08: RES 2,L },
            0x96 => gbasm! { 16: RES 2,(HL) },
            0x97 => gbasm! { 08: RES 2,A },
            0x98 => gbasm! { 08: RES 3,B },
            0x99 => gbasm! { 08: RES 3,C },
            0x9A => gbasm! { 08: RES 3,D },
            0x9B => gbasm! { 08: RES 3,E },
            0x9C => gbasm! { 08: RES 3,H },
            0x9D => gbasm! { 08: RES 3,L },
            0x9E => gbasm! { 16: RES 3,(HL) },
            0x9F => gbasm! { 08: RES 3,A },
            0xA0 => gbasm! { 08: RES 4,B },
            0xA1 => gbasm! { 08: RES 4,C },
            0xA2 => gbasm! { 08: RES 4,D },
            0xA3 => gbasm! { 08: RES 4,E },
            0xA4 => gbasm! { 08: RES 4,H },
            0xA5 => gbasm! { 08: RES 4,L },
            0xA6 => gbasm! { 16: RES 4,(HL) },
            0xA7 => gbasm! { 08: RES 4,A },
            0xA8 => gbasm! { 08: RES 5,B },
            0xA9 => gbasm! { 08: RES 5,C },
            0xAA => gbasm! { 08: RES 5,D },
            0xAB => gbasm! { 08: RES 5,E },
            0xAC => gbasm! { 08: RES 5,H },
            0xAD => gbasm! { 08: RES 5,L },
            0xAE => gbasm! { 16: RES 5,(HL) },
            0xAF => gbasm! { 08: RES 5,A },
            0xB0 => gbasm! { 08: RES 6,B },
            0xB1 => gbasm! { 08: RES 6,C },
            0xB2 => gbasm! { 08: RES 6,D },
            0xB3 => gbasm! { 08: RES 6,E },
            0xB4 => gbasm! { 08: RES 6,H },
            0xB5 => gbasm! { 08: RES 6,L },
            0xB6 => gbasm! { 16: RES 6,(HL) },
            0xB7 => gbasm! { 08: RES 6,A },
            0xB8 => gbasm! { 08: RES 7,B },
            0xB9 => gbasm! { 08: RES 7,C },
            0xBA => gbasm! { 08: RES 7,D },
            0xBB => gbasm! { 08: RES 7,E },
            0xBC => gbasm! { 08: RES 7,H },
            0xBD => gbasm! { 08: RES 7,L },
            0xBE => gbasm! { 16: RES 7,(HL) },
            0xBF => gbasm! { 08: RES 7,A },
            0xC0 => gbasm! { 08: SET 0,B },
            0xC1 => gbasm! { 08: SET 0,C },
            0xC2 => gbasm! { 08: SET 0,D },
            0xC3 => gbasm! { 08: SET 0,E },
            0xC4 => gbasm! { 08: SET 0,H },
            0xC5 => gbasm! { 08: SET 0,L },
            0xC6 => gbasm! { 16: SET 0,(HL) },
            0xC7 => gbasm! { 08: SET 0,A },
            0xC8 => gbasm! { 08: SET 1,B },
            0xC9 => gbasm! { 08: SET 1,C },
            0xCA => gbasm! { 08: SET 1,D },
            0xCB => gbasm! { 08: SET 1,E },
            0xCC => gbasm! { 08: SET 1,H },
            0xCD => gbasm! { 08: SET 1,L },
            0xCE => gbasm! { 16: SET 1,(HL) },
            0xCF => gbasm! { 08: SET 1,A },
            0xD0 => gbasm! { 08: SET 2,B },
            0xD1 => gbasm! { 08: SET 2,C },
            0xD2 => gbasm! { 08: SET 2,D },
            0xD3 => gbasm! { 08: SET 2,E },
            0xD4 => gbasm! { 08: SET 2,H },
            0xD5 => gbasm! { 08: SET 2,L },
            0xD6 => gbasm! { 16: SET 2,(HL) },
            0xD7 => gbasm! { 08: SET 2,A },
            0xD8 => gbasm! { 08: SET 3,B },
            0xD9 => gbasm! { 08: SET 3,C },
            0xDA => gbasm! { 08: SET 3,D },
            0xDB => gbasm! { 08: SET 3,E },
            0xDC => gbasm! { 08: SET 3,H },
            0xDD => gbasm! { 08: SET 3,L },
            0xDE => gbasm! { 16: SET 3,(HL) },
            0xDF => gbasm! { 08: SET 3,A },
            0xE0 => gbasm! { 08: SET 4,B },
            0xE1 => gbasm! { 08: SET 4,C },
            0xE2 => gbasm! { 08: SET 4,D },
            0xE3 => gbasm! { 08: SET 4,E },
            0xE4 => gbasm! { 08: SET 4,H },
            0xE5 => gbasm! { 08: SET 4,L },
            0xE6 => gbasm! { 16: SET 4,(HL) },
            0xE7 => gbasm! { 08: SET 4,A },
            0xE8 => gbasm! { 08: SET 5,B },
            0xE9 => gbasm! { 08: SET 5,C },
            0xEA => gbasm! { 08: SET 5,D },
            0xEB => gbasm! { 08: SET 5,E },
            0xEC => gbasm! { 08: SET 5,H },
            0xED => gbasm! { 08: SET 5,L },
            0xEE => gbasm! { 16: SET 5,(HL) },
            0xEF => gbasm! { 08: SET 5,A },
            0xF0 => gbasm! { 08: SET 6,B },
            0xF1 => gbasm! { 08: SET 6,C },
            0xF2 => gbasm! { 08: SET 6,D },
            0xF3 => gbasm! { 08: SET 6,E },
            0xF4 => gbasm! { 08: SET 6,H },
            0xF5 => gbasm! { 08: SET 6,L },
            0xF6 => gbasm! { 16: SET 6,(HL) },
            0xF7 => gbasm! { 08: SET 6,A },
            0xF8 => gbasm! { 08: SET 7,B },
            0xF9 => gbasm! { 08: SET 7,C },
            0xFA => gbasm! { 08: SET 7,D },
            0xFB => gbasm! { 08: SET 7,E },
            0xFC => gbasm! { 08: SET 7,H },
            0xFD => gbasm! { 08: SET 7,L },
            0xFE => gbasm! { 16: SET 7,(HL) },
            0xFF => gbasm! { 08: SET 7,A },

            opcode => panic!("invalid instruction opcode: 0xCB {:#02X}", opcode),
        },

        opcode => panic!("invalid instruction opcode: {:#02X}", opcode),
    };

    Some(instruction)
}
