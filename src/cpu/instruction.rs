use std::rc::Rc;

use super::{CpuError, CpuState, Result};
use crate::cpu::fetch::Fetcher;
use crate::cpu::register::{Reg16, Reg8};
use crate::MemoryBus;

mod alu;
mod bit;
mod jump;
mod load;
mod misc;
mod shift;

use self::{alu::*, bit::*, jump::*, load::*, misc::*, shift::*};

#[derive(Debug)]
pub enum Instruction {
    // Load instructions
    LD(Ld),
    LDD(Ldd),
    LDI(Ldi),
    PUSH(Push),
    POP(Pop),

    // ALU instructions
    LDHL(LdHl),
    ADD(Add),
    ADC(Adc),
    SUB(Sub),
    SBC(Sbc),
    AND(And),
    OR(Or),
    XOR(Xor),
    CP(Cp),
    INC(Inc),
    DEC(Dec),

    // Miscellaneous instructions
    SWAP(Swap),
    DAA(Daa),
    CPL(Cpl),
    CCF(Ccf),
    SCF(Scf),
    NOP(Nop),
    HALT(Halt),
    STOP(Stop),
    DI(Di),
    EI(Ei),
    RST(Rst),

    // Rotate and shift instructions
    RLCA(Rlca),
    RLA(Rla),
    RRCA(Rrca),
    RRA(Rra),
    RLC(Rlc),
    RL(Rl),
    RRC(Rrc),
    RR(Rr),
    SLA(Sla),
    SRA(Sra),
    SRL(Srl),

    // Bit instructions
    BIT(Bit),
    SET(Set),
    RES(Res),

    // Jump instructions
    JP(Jp),
    JR(Jr),

    // Call and return instructions
    CALL(Call),
    RET(Ret),
    RETI(Reti),
}

impl Instruction {
    /// Takes 4, 8 or 12 clock cycles, depending on the length of the instruction
    pub async fn fetch_decode(fetcher: &Fetcher) -> Result<Instruction> {
        use Condition as Cond;
        use Instruction::*;
        use Reg16::*;
        use Reg8::*;

        let instruction = match fetcher.fetch_u8().await {
            0x00 => NOP(Nop::None),                                        // nop
            0x01 => LD(Ld::RR_NN(BC, fetcher.fetch_u16().await)),          // ld BC, nnnn
            0x02 => LD(Ld::BCI_A),                                         // ld (BC), A
            0x03 => INC(Inc::RR(BC)),                                      // inc BC
            0x04 => INC(Inc::R(B)),                                        // inc B
            0x05 => DEC(Dec::R(B)),                                        // dec B
            0x06 => LD(Ld::R_N(B, fetcher.fetch_u8().await)),              // ld B nn
            0x07 => RLCA(Rlca::None),                                      // rlca
            0x08 => LD(Ld::NNI_SP(fetcher.fetch_u16().await)),             // ld (nnnn), SP
            0x09 => ADD(Add::HL_RR(BC)),                                   // add HL, BC
            0x0A => LD(Ld::A_BCI),                                         // ld A, (BC)
            0x0B => DEC(Dec::RR(BC)),                                      // dec BC
            0x0C => INC(Inc::R(C)),                                        // inc C
            0x0D => DEC(Dec::R(C)),                                        // dec C
            0x0E => LD(Ld::R_N(C, fetcher.fetch_u8().await)),              // ld C, nn
            0x0F => RRCA(Rrca::None),                                      // rrca
            0x10 => STOP(Stop::None),                                      // stop nn
            0x11 => LD(Ld::RR_NN(DE, fetcher.fetch_u16().await)),          // ld DE, nnnn
            0x12 => LD(Ld::DEI_A),                                         // ld (DE), A
            0x13 => INC(Inc::RR(DE)),                                      // inc DE
            0x14 => INC(Inc::R(D)),                                        // inc D
            0x15 => DEC(Dec::R(D)),                                        // dec D
            0x16 => LD(Ld::R_N(D, fetcher.fetch_u8().await)),              // ld D, nn
            0x17 => RLA(Rla::None),                                        // rla
            0x18 => JR(Jr::PCD(fetcher.fetch_i8().await)),                 // jr PC+dd
            0x19 => ADD(Add::HL_RR(DE)),                                   // add HL, DE
            0x1A => LD(Ld::A_DEI),                                         // ld A, (DE)
            0x1B => DEC(Dec::RR(DE)),                                      // dec DE
            0x1C => INC(Inc::R(E)),                                        // inc E
            0x1D => DEC(Dec::R(E)),                                        // dec E
            0x1E => LD(Ld::R_N(E, fetcher.fetch_u8().await)),              // ld E, nn
            0x1F => RRA(Rra::None),                                        // rra
            0x20 => JR(Jr::F_PCD(Cond::NZ, fetcher.fetch_i8().await)),     // jr NZ, PC+dd
            0x21 => LD(Ld::RR_NN(HL, fetcher.fetch_u16().await)),          // ld HL, nnnn
            0x22 => LDI(Ldi::HLI_A),                                       // ldi (HL), A
            0x23 => INC(Inc::RR(HL)),                                      // inc HL
            0x24 => INC(Inc::R(H)),                                        // inc H
            0x25 => DEC(Dec::R(H)),                                        // dec H
            0x26 => LD(Ld::R_N(H, fetcher.fetch_u8().await)),              // ld H, nn
            0x27 => DAA(Daa::None),                                        // daa
            0x28 => JR(Jr::F_PCD(Cond::Z, fetcher.fetch_i8().await)),      // jr Z, PC+dd
            0x29 => ADD(Add::HL_RR(HL)),                                   // add HL, HL
            0x2A => LDI(Ldi::A_HLI),                                       // ldi A, (HL)
            0x2B => DEC(Dec::RR(HL)),                                      // dec HL
            0x2C => INC(Inc::R(L)),                                        // inc L
            0x2D => DEC(Dec::R(L)),                                        // dec L
            0x2E => LD(Ld::R_N(L, fetcher.fetch_u8().await)),              // ld L, nn
            0x2F => CPL(Cpl::None),                                        // cpl
            0x30 => JR(Jr::F_PCD(Cond::NC, fetcher.fetch_i8().await)),     // jr NC, PC+dd
            0x31 => LD(Ld::RR_NN(SP, fetcher.fetch_u16().await)),          // ld SP, nnnn
            0x32 => LDD(Ldd::HLI_A),                                       // ldd (HL), A
            0x33 => INC(Inc::RR(SP)),                                      // inc SP
            0x34 => INC(Inc::HLI),                                         // inc (HL)
            0x35 => DEC(Dec::HLI),                                         // dec (HL)
            0x36 => LD(Ld::HLI_N(fetcher.fetch_u8().await)),               // ld (HL), nn
            0x37 => SCF(Scf::None),                                        // scf
            0x38 => JR(Jr::F_PCD(Cond::C, fetcher.fetch_i8().await)),      // jr C, PC+dd
            0x39 => ADD(Add::HL_RR(SP)),                                   // add HL, SP
            0x3A => LDD(Ldd::A_HLI),                                       // ldd A, (HL)
            0x3B => DEC(Dec::RR(SP)),                                      // dec SP
            0x3C => INC(Inc::R(A)),                                        // inc A
            0x3D => DEC(Dec::R(A)),                                        // dec A
            0x3E => LD(Ld::R_N(A, fetcher.fetch_u8().await)),              // ld A, nn
            0x3F => CCF(Ccf::None),                                        // ccf
            0x40 => LD(Ld::R_R(B, B)),                                     // ld B, B
            0x41 => LD(Ld::R_R(B, C)),                                     // ld B, C
            0x42 => LD(Ld::R_R(B, D)),                                     // ld B, D
            0x43 => LD(Ld::R_R(B, E)),                                     // ld B, E
            0x44 => LD(Ld::R_R(B, H)),                                     // ld B, H
            0x45 => LD(Ld::R_R(B, L)),                                     // ld B, L
            0x46 => LD(Ld::R_HLI(B)),                                      // ld B, (HL)
            0x47 => LD(Ld::R_R(B, A)),                                     // ld B, A
            0x48 => LD(Ld::R_R(C, B)),                                     // ld C, B
            0x49 => LD(Ld::R_R(C, C)),                                     // ld C, C
            0x4A => LD(Ld::R_R(C, D)),                                     // ld C, D
            0x4B => LD(Ld::R_R(C, E)),                                     // ld C, E
            0x4C => LD(Ld::R_R(C, H)),                                     // ld C, H
            0x4D => LD(Ld::R_R(C, L)),                                     // ld C, L
            0x4E => LD(Ld::R_HLI(C)),                                      // ld C, (HL)
            0x4F => LD(Ld::R_R(C, A)),                                     // ld C, A
            0x50 => LD(Ld::R_R(D, B)),                                     // ld D, B
            0x51 => LD(Ld::R_R(D, C)),                                     // ld D, C
            0x52 => LD(Ld::R_R(D, D)),                                     // ld D, D
            0x53 => LD(Ld::R_R(D, E)),                                     // ld D, E
            0x54 => LD(Ld::R_R(D, H)),                                     // ld D, H
            0x55 => LD(Ld::R_R(D, L)),                                     // ld D, L
            0x56 => LD(Ld::R_HLI(D)),                                      // ld D, (HL)
            0x57 => LD(Ld::R_R(D, A)),                                     // ld D, A
            0x58 => LD(Ld::R_R(E, B)),                                     // ld E, B
            0x59 => LD(Ld::R_R(E, C)),                                     // ld E, C
            0x5A => LD(Ld::R_R(E, D)),                                     // ld E, D
            0x5B => LD(Ld::R_R(E, E)),                                     // ld E, E
            0x5C => LD(Ld::R_R(E, H)),                                     // ld E, H
            0x5D => LD(Ld::R_R(E, L)),                                     // ld E, L
            0x5E => LD(Ld::R_HLI(E)),                                      // ld E, (HL)
            0x5F => LD(Ld::R_R(E, A)),                                     // ld E, A
            0x60 => LD(Ld::R_R(H, B)),                                     // ld H, B
            0x61 => LD(Ld::R_R(H, C)),                                     // ld H, C
            0x62 => LD(Ld::R_R(H, D)),                                     // ld H, D
            0x63 => LD(Ld::R_R(H, E)),                                     // ld H, E
            0x64 => LD(Ld::R_R(H, H)),                                     // ld H, H
            0x65 => LD(Ld::R_R(H, L)),                                     // ld H, L
            0x66 => LD(Ld::R_HLI(H)),                                      // ld H, (HL)
            0x67 => LD(Ld::R_R(H, A)),                                     // ld H, A
            0x68 => LD(Ld::R_R(L, B)),                                     // ld L, B
            0x69 => LD(Ld::R_R(L, C)),                                     // ld L, C
            0x6A => LD(Ld::R_R(L, D)),                                     // ld L, D
            0x6B => LD(Ld::R_R(L, E)),                                     // ld L, E
            0x6C => LD(Ld::R_R(L, H)),                                     // ld L, H
            0x6D => LD(Ld::R_R(L, L)),                                     // ld L, L
            0x6E => LD(Ld::R_HLI(L)),                                      // ld L, (HL)
            0x6F => LD(Ld::R_R(L, A)),                                     // ld L, A
            0x70 => LD(Ld::HLI_R(B)),                                      // ld (HL), B
            0x71 => LD(Ld::HLI_R(C)),                                      // ld (HL), C
            0x72 => LD(Ld::HLI_R(D)),                                      // ld (HL), D
            0x73 => LD(Ld::HLI_R(E)),                                      // ld (HL), E
            0x74 => LD(Ld::HLI_R(H)),                                      // ld (HL), H
            0x75 => LD(Ld::HLI_R(L)),                                      // ld (HL), L
            0x76 => HALT(Halt::None),                                      // halt
            0x77 => LD(Ld::HLI_R(A)),                                      // (HL), A
            0x78 => LD(Ld::R_R(A, B)),                                     // ld A, B
            0x79 => LD(Ld::R_R(A, C)),                                     // ld A, C
            0x7A => LD(Ld::R_R(A, D)),                                     // ld A, D
            0x7B => LD(Ld::R_R(A, E)),                                     // ld A, E
            0x7C => LD(Ld::R_R(A, H)),                                     // ld A, H
            0x7D => LD(Ld::R_R(A, L)),                                     // ld A, L
            0x7E => LD(Ld::R_HLI(A)),                                      // ld A, (HL)
            0x7F => LD(Ld::R_R(A, A)),                                     // ld A, A
            0x80 => ADD(Add::A_R(B)),                                      // add A, B
            0x81 => ADD(Add::A_R(C)),                                      // add A, C
            0x82 => ADD(Add::A_R(D)),                                      // add A, D
            0x83 => ADD(Add::A_R(E)),                                      // add A, E
            0x84 => ADD(Add::A_R(H)),                                      // add A, H
            0x85 => ADD(Add::A_R(L)),                                      // add A, L
            0x86 => ADD(Add::A_HLI),                                       // add A, (HL)
            0x87 => ADD(Add::A_R(A)),                                      // add A, A
            0x88 => ADC(Adc::A_R(B)),                                      // adc A, B
            0x89 => ADC(Adc::A_R(C)),                                      // adc A, C
            0x8A => ADC(Adc::A_R(D)),                                      // adc A, D
            0x8B => ADC(Adc::A_R(E)),                                      // adc A, E
            0x8C => ADC(Adc::A_R(H)),                                      // adc A, H
            0x8D => ADC(Adc::A_R(L)),                                      // adc A, L
            0x8E => ADC(Adc::A_HLI),                                       // adc A, (HL)
            0x8F => ADC(Adc::A_R(A)),                                      // adc A, A
            0x90 => SUB(Sub::R(B)),                                        // sub B
            0x91 => SUB(Sub::R(C)),                                        // sub C
            0x92 => SUB(Sub::R(D)),                                        // sub D
            0x93 => SUB(Sub::R(E)),                                        // sub E
            0x94 => SUB(Sub::R(H)),                                        // sub H
            0x95 => SUB(Sub::R(L)),                                        // sub L
            0x96 => SUB(Sub::HLI),                                         // sub (HL)
            0x97 => SUB(Sub::R(A)),                                        // sub A
            0x98 => SBC(Sbc::A_R(B)),                                      // sbc A, B
            0x99 => SBC(Sbc::A_R(C)),                                      // sbc A, C
            0x9A => SBC(Sbc::A_R(D)),                                      // sbc A, D
            0x9B => SBC(Sbc::A_R(E)),                                      // sbc A, E
            0x9C => SBC(Sbc::A_R(H)),                                      // sbc A, H
            0x9D => SBC(Sbc::A_R(L)),                                      // sbc A, L
            0x9E => SBC(Sbc::A_HLI),                                       // sbc A, (HL)
            0x9F => SBC(Sbc::A_R(A)),                                      // sbc A, A
            0xA0 => AND(And::R(B)),                                        // and B
            0xA1 => AND(And::R(C)),                                        // and C
            0xA2 => AND(And::R(D)),                                        // and D
            0xA3 => AND(And::R(E)),                                        // and E
            0xA4 => AND(And::R(H)),                                        // and H
            0xA5 => AND(And::R(L)),                                        // and L
            0xA6 => AND(And::HLI),                                         // and (HL)
            0xA7 => AND(And::R(A)),                                        // and A
            0xA8 => XOR(Xor::R(B)),                                        // xor B
            0xA9 => XOR(Xor::R(C)),                                        // xor C
            0xAA => XOR(Xor::R(D)),                                        // xor D
            0xAB => XOR(Xor::R(E)),                                        // xor E
            0xAC => XOR(Xor::R(H)),                                        // xor H
            0xAD => XOR(Xor::R(L)),                                        // xor L
            0xAE => XOR(Xor::HLI),                                         // xor (HL)
            0xAF => XOR(Xor::R(A)),                                        // xor A
            0xB0 => OR(Or::R(B)),                                          // or B
            0xB1 => OR(Or::R(C)),                                          // or C
            0xB2 => OR(Or::R(D)),                                          // or D
            0xB3 => OR(Or::R(E)),                                          // or E
            0xB4 => OR(Or::R(H)),                                          // or H
            0xB5 => OR(Or::R(L)),                                          // or L
            0xB6 => OR(Or::HLI),                                           // or (HL)
            0xB7 => OR(Or::R(A)),                                          // or A
            0xB8 => CP(Cp::R(B)),                                          // cp B
            0xB9 => CP(Cp::R(C)),                                          // cp C
            0xBA => CP(Cp::R(D)),                                          // cp D
            0xBB => CP(Cp::R(E)),                                          // cp E
            0xBC => CP(Cp::R(H)),                                          // cp H
            0xBD => CP(Cp::R(L)),                                          // cp L
            0xBE => CP(Cp::HLI),                                           // cp A, (HL)
            0xBF => CP(Cp::R(A)),                                          // cp A, A
            0xC0 => RET(Ret::F(Cond::NZ)),                                 // ret NZ
            0xC1 => POP(Pop::RR(BC)),                                      // pop BC
            0xC2 => JP(Jp::F_NN(Cond::NZ, fetcher.fetch_u16().await)),     // jp NZ, nnnn
            0xC3 => JP(Jp::NN(fetcher.fetch_u16().await)),                 // jp nnnn
            0xC4 => CALL(Call::F_NN(Cond::NZ, fetcher.fetch_u16().await)), // call NZ, nnnn
            0xC5 => PUSH(Push::RR(BC)),                                    // push BC
            0xC6 => ADD(Add::A_N(fetcher.fetch_u8().await)),               // add A, nn
            0xC7 => RST(Rst::N(0x00)),                                     // rst 00H
            0xC8 => RET(Ret::F(Cond::Z)),                                  // ret Z
            0xC9 => RET(Ret::None),                                        // ret
            0xCA => JP(Jp::F_NN(Cond::Z, fetcher.fetch_u16().await)),      // jp Z, nnnn
            0xCC => CALL(Call::F_NN(Cond::Z, fetcher.fetch_u16().await)),  // call Z, nnnn
            0xCD => CALL(Call::NN(fetcher.fetch_u16().await)),             // call nnnn
            0xCE => ADC(Adc::A_N(fetcher.fetch_u8().await)),               // adc A, nn
            0xCF => RST(Rst::N(0x08)),                                     // rst 08H
            0xD0 => RET(Ret::F(Cond::NC)),                                 // ret NC
            0xD1 => POP(Pop::RR(DE)),                                      // pop DE
            0xD2 => JP(Jp::F_NN(Cond::NC, fetcher.fetch_u16().await)),     // jp NC, nnnn
            0xD4 => CALL(Call::F_NN(Cond::NC, fetcher.fetch_u16().await)), // call NC, nnnn
            0xD5 => PUSH(Push::RR(DE)),                                    // push DE
            0xD6 => SUB(Sub::N(fetcher.fetch_u8().await)),                 // sub nn
            0xD7 => RST(Rst::N(0x10)),                                     // rst 10H
            0xD8 => RET(Ret::F(Cond::C)),                                  // ret C
            0xD9 => RETI(Reti::None),                                      // reti
            0xDA => JP(Jp::F_NN(Cond::C, fetcher.fetch_u16().await)),      // jp C, nnnn
            0xDC => CALL(Call::F_NN(Cond::C, fetcher.fetch_u16().await)),  // call C, nnnn
            0xDE => SBC(Sbc::A_N(fetcher.fetch_u8().await)),               // sbc A, nn
            0xDF => RST(Rst::N(0x18)),                                     // rst 18H
            0xE0 => LD(Ld::HIN_A(fetcher.fetch_u8().await)),               // ldh (nn), A
            0xE1 => POP(Pop::RR(HL)),                                      // pop HL
            0xE2 => LD(Ld::HIC_A),                                         // ld (C), A
            0xE5 => PUSH(Push::RR(HL)),                                    // push HL
            0xE6 => AND(And::N(fetcher.fetch_u8().await)),                 // and nn
            0xE7 => RST(Rst::N(0x20)),                                     // rst 20H
            0xE8 => ADD(Add::SP_D(fetcher.fetch_i8().await)),              // add SP, nn
            0xE9 => JP(Jp::HL),                                            // jp HL
            0xEA => LD(Ld::NNI_A(fetcher.fetch_u16().await)),              // ld (nnnn), A
            0xEE => XOR(Xor::N(fetcher.fetch_u8().await)),                 // xor nn
            0xEF => RST(Rst::N(0x28)),                                     // rst 28H
            0xF0 => LD(Ld::A_HIN(fetcher.fetch_u8().await)),               // ldh A, (nn)
            0xF1 => POP(Pop::RR(AF)),                                      // pop AF
            0xF2 => LD(Ld::A_HIC),                                         // ld A, (C)
            0xF3 => DI(Di::None),                                          // di
            0xF5 => PUSH(Push::RR(AF)),                                    // push AF
            0xF6 => OR(Or::N(fetcher.fetch_u8().await)),                   // or nn
            0xF7 => RST(Rst::N(0x30)),                                     // rst 30H
            0xF8 => LDHL(LdHl::HL_SPD(fetcher.fetch_i8().await)),          // ld HL, SP+nn
            0xF9 => LD(Ld::SP_HL),                                         // ld SP, HL
            0xFA => LD(Ld::A_NNI(fetcher.fetch_u16().await)),              // ld A, (nnnn)
            0xFB => EI(Ei::None),                                          // ei
            0xFE => CP(Cp::N(fetcher.fetch_u8().await)),                   // cp nn
            0xFF => RST(Rst::N(0x38)),                                     // rst 38H
            0xCB => Self::decode_prefixed(fetcher.fetch_u8().await),
            op => return Err(CpuError::InvalidInstruction(op)),
        };

        Ok(instruction)
    }

    fn decode_prefixed(byte: u8) -> Instruction {
        use Instruction::*;
        use Reg8::*;

        macro_rules! op {
            ($mnemonic:ident, $type:ty, $op:expr) => {
                match $op & 0b_0000_0111 {
                    0 => $mnemonic(<$type>::R(B)),
                    1 => $mnemonic(<$type>::R(C)),
                    2 => $mnemonic(<$type>::R(D)),
                    3 => $mnemonic(<$type>::R(E)),
                    4 => $mnemonic(<$type>::R(H)),
                    5 => $mnemonic(<$type>::R(L)),
                    6 => $mnemonic(<$type>::HLI),
                    7 => $mnemonic(<$type>::R(A)),
                    _ => unreachable!(),
                }
            };
            ($mnemonic:ident, $type:ty, $op:expr, $bit:expr) => {
                match $op & 0b_0000_0111 {
                    0 => $mnemonic(<$type>::N_R($bit, B)),
                    1 => $mnemonic(<$type>::N_R($bit, C)),
                    2 => $mnemonic(<$type>::N_R($bit, D)),
                    3 => $mnemonic(<$type>::N_R($bit, E)),
                    4 => $mnemonic(<$type>::N_R($bit, H)),
                    5 => $mnemonic(<$type>::N_R($bit, L)),
                    6 => $mnemonic(<$type>::N_HLI($bit)),
                    7 => $mnemonic(<$type>::N_R($bit, A)),
                    _ => unreachable!(),
                }
            };
        }

        match byte {
            op @ 0x00..=0x07 => op!(RLC, Rlc, op),
            op @ 0x08..=0x0F => op!(RRC, Rrc, op),
            op @ 0x10..=0x17 => op!(RL, Rl, op),
            op @ 0x18..=0x1F => op!(RR, Rr, op),
            op @ 0x20..=0x27 => op!(SLA, Sla, op),
            op @ 0x28..=0x2F => op!(SRA, Sra, op),
            op @ 0x30..=0x37 => op!(SWAP, Swap, op),
            op @ 0x38..=0x3F => op!(SRL, Srl, op),
            op @ 0x40..=0x7F => op!(BIT, Bit, op, (op >> 3) & 0b_0000_0111),
            op @ 0x80..=0xBF => op!(RES, Res, op, (op >> 3) & 0b_0000_0111),
            op @ 0xC0..=0xFF => op!(SET, Set, op, (op >> 3) & 0b_0000_0111),
        }
    }

    pub async fn execute(&self, cpu: Rc<CpuState>, bus: Rc<MemoryBus>) {
        use Instruction::*;

        match self {
            LD(instruction) => instruction.execute(cpu, bus).await,
            LDD(instruction) => instruction.execute(cpu, bus).await,
            LDI(instruction) => instruction.execute(cpu, bus).await,
            PUSH(instruction) => instruction.execute(cpu, bus).await,
            POP(instruction) => instruction.execute(cpu, bus).await,
            LDHL(instruction) => instruction.execute(cpu, bus).await,
            ADD(instruction) => instruction.execute(cpu, bus).await,
            ADC(instruction) => instruction.execute(cpu, bus).await,
            SUB(instruction) => instruction.execute(cpu, bus).await,
            SBC(instruction) => instruction.execute(cpu, bus).await,
            AND(instruction) => instruction.execute(cpu, bus).await,
            OR(instruction) => instruction.execute(cpu, bus).await,
            XOR(instruction) => instruction.execute(cpu, bus).await,
            CP(instruction) => instruction.execute(cpu, bus).await,
            INC(instruction) => instruction.execute(cpu, bus).await,
            DEC(instruction) => instruction.execute(cpu, bus).await,
            SWAP(instruction) => instruction.execute(cpu, bus).await,
            DAA(instruction) => instruction.execute(cpu, bus).await,
            CPL(instruction) => instruction.execute(cpu, bus).await,
            CCF(instruction) => instruction.execute(cpu, bus).await,
            SCF(instruction) => instruction.execute(cpu, bus).await,
            NOP(instruction) => instruction.execute(cpu, bus).await,
            HALT(instruction) => instruction.execute(cpu, bus).await,
            STOP(instruction) => instruction.execute(cpu, bus).await,
            DI(instruction) => instruction.execute(cpu, bus).await,
            EI(instruction) => instruction.execute(cpu, bus).await,
            RST(instruction) => instruction.execute(cpu, bus).await,
            RLCA(instruction) => instruction.execute(cpu, bus).await,
            RLA(instruction) => instruction.execute(cpu, bus).await,
            RRCA(instruction) => instruction.execute(cpu, bus).await,
            RRA(instruction) => instruction.execute(cpu, bus).await,
            RLC(instruction) => instruction.execute(cpu, bus).await,
            RL(instruction) => instruction.execute(cpu, bus).await,
            RRC(instruction) => instruction.execute(cpu, bus).await,
            RR(instruction) => instruction.execute(cpu, bus).await,
            SLA(instruction) => instruction.execute(cpu, bus).await,
            SRA(instruction) => instruction.execute(cpu, bus).await,
            SRL(instruction) => instruction.execute(cpu, bus).await,
            BIT(instruction) => instruction.execute(cpu, bus).await,
            SET(instruction) => instruction.execute(cpu, bus).await,
            RES(instruction) => instruction.execute(cpu, bus).await,
            JP(instruction) => instruction.execute(cpu, bus).await,
            JR(instruction) => instruction.execute(cpu, bus).await,
            CALL(instruction) => instruction.execute(cpu, bus).await,
            RET(instruction) => instruction.execute(cpu, bus).await,
            RETI(instruction) => instruction.execute(cpu, bus).await,
        }
    }
}
