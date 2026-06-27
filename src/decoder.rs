use crate::errors::SimError;
use crate::instructions::Instruction;

// =========================================================================
// Real Mathematical Logic for Bit Extraction & Sign-Extension
// =========================================================================

/// Extracts fields for R-type instruction formats:
/// Returns (rd, funct3, rs1, rs2, funct7)
pub fn extract_r_fields(insn: u32) -> (u8, u8, u8, u8, u8) {
    let rd = ((insn >> 7) & 0x1F) as u8;
    let funct3 = ((insn >> 12) & 0x07) as u8;
    let rs1 = ((insn >> 15) & 0x1F) as u8;
    let rs2 = ((insn >> 20) & 0x1F) as u8;
    let funct7 = ((insn >> 25) & 0x7F) as u8;
    (rd, funct3, rs1, rs2, funct7)
}

/// Extracts fields for I-type instruction formats:
/// Returns (rd, funct3, rs1, sign-extended 12-bit imm)
pub fn extract_i_fields(insn: u32) -> (u8, u8, u8, i32) {
    let rd = ((insn >> 7) & 0x1F) as u8;
    let funct3 = ((insn >> 12) & 0x07) as u8;
    let rs1 = ((insn >> 15) & 0x1F) as u8;
    // Arithmetic shift right of a casted i32 automatically sign-extends
    let imm = (insn as i32) >> 20;
    (rd, funct3, rs1, imm)
}

/// Extracts fields for S-type instruction formats:
/// Returns (funct3, rs1, rs2, sign-extended 12-bit imm)
pub fn extract_s_fields(insn: u32) -> (u8, u8, u8, i32) {
    let funct3 = ((insn >> 12) & 0x07) as u8;
    let rs1 = ((insn >> 15) & 0x1F) as u8;
    let rs2 = ((insn >> 20) & 0x1F) as u8;
    // Reconstruct imm[11:5] from bits 31:25 and imm[4:0] from bits 11:7.
    // Casting and shifting arithmetically sign-extends the upper part.
    let imm = ((insn as i32) >> 25) << 5 | (((insn >> 7) & 0x1F) as i32);
    (funct3, rs1, rs2, imm)
}

/// Extracts fields for B-type instruction formats:
/// Returns (funct3, rs1, rs2, sign-extended 13-bit imm)
pub fn extract_b_fields(insn: u32) -> (u8, u8, u8, i32) {
    let funct3 = ((insn >> 12) & 0x07) as u8;
    let rs1 = ((insn >> 15) & 0x1F) as u8;
    let rs2 = ((insn >> 20) & 0x1F) as u8;

    // Extract individual scrambled bits for branch offset
    let imm_12 = ((insn as i32) >> 31) << 12; // sign-extended to upper 20 bits
    let imm_11 = (((insn >> 7) & 0x1) as i32) << 11;
    let imm_10_5 = (((insn >> 25) & 0x3F) as i32) << 5;
    let imm_4_1 = (((insn >> 8) & 0xF) as i32) << 1;
    let imm = imm_12 | imm_11 | imm_10_5 | imm_4_1;

    (funct3, rs1, rs2, imm)
}

/// Extracts fields for U-type instruction formats:
/// Returns (rd, unsigned 20-bit imm left-shifted by 12)
pub fn extract_u_fields(insn: u32) -> (u8, u32) {
    let rd = ((insn >> 7) & 0x1F) as u8;
    let imm = insn & 0xFFFFF000;
    (rd, imm)
}

/// Extracts fields for J-type instruction formats:
/// Returns (rd, sign-extended 21-bit imm)
pub fn extract_j_fields(insn: u32) -> (u8, i32) {
    let rd = ((insn >> 7) & 0x1F) as u8;

    // Extract J-type immediate bits
    let imm_20 = ((insn as i32) >> 31) << 20; // sign-extended to upper 12 bits
    let imm_19_12 = (((insn >> 12) & 0xFF) as i32) << 12;
    let imm_11 = (((insn >> 20) & 0x1) as i32) << 11;
    let imm_10_1 = (((insn >> 21) & 0x3FF) as i32) << 1;
    let imm = imm_20 | imm_19_12 | imm_11 | imm_10_1;

    (rd, imm)
}

/// Decodes a raw 32-bit RISC-V instruction word into an `Instruction` enum.
/// Returns `Err(SimError::IllegalInstruction)` if the instruction is invalid or unsupported.
pub fn decode(insn: u32) -> Result<Instruction, SimError> {
    let opcode = insn & 0x7F;

    match opcode {
        // LUI (Load Upper Immediate)
        0x37 => {
            let (rd, imm) = extract_u_fields(insn);
            Ok(Instruction::Lui { rd, imm })
        }

        // AUIPC (Add Upper Immediate to PC)
        0x17 => {
            let (rd, imm) = extract_u_fields(insn);
            Ok(Instruction::Auipc { rd, imm })
        }

        // JAL (Jump and Link) - J-type
        0x6F => {
            let (rd, imm) = extract_j_fields(insn);
            Ok(Instruction::Jal { rd, imm })
        }

        // JALR (Jump and Link Register) - I-type
        0x67 => {
            let (rd, funct3, rs1, imm) = extract_i_fields(insn);
            if funct3 == 0x0 {
                Ok(Instruction::Jalr { rd, rs1, imm })
            } else {
                Err(SimError::IllegalInstruction(insn))
            }
        }

        // Branch instructions - B-type
        0x63 => {
            let (funct3, rs1, rs2, imm) = extract_b_fields(insn);
            match funct3 {
                0x0 => Ok(Instruction::Beq { rs1, rs2, imm }),
                0x1 => Ok(Instruction::Bne { rs1, rs2, imm }),
                0x4 => Ok(Instruction::Blt { rs1, rs2, imm }),
                0x5 => Ok(Instruction::Bge { rs1, rs2, imm }),
                0x6 => Ok(Instruction::Bltu { rs1, rs2, imm }),
                0x7 => Ok(Instruction::Bgeu { rs1, rs2, imm }),
                _ => Err(SimError::IllegalInstruction(insn)),
            }
        }

        // Load instructions - I-type
        0x03 => {
            let (rd, funct3, rs1, imm) = extract_i_fields(insn);
            match funct3 {
                0x0 => Ok(Instruction::Lb { rd, rs1, imm }),
                0x1 => Ok(Instruction::Lh { rd, rs1, imm }),
                0x2 => Ok(Instruction::Lw { rd, rs1, imm }),
                0x4 => Ok(Instruction::Lbu { rd, rs1, imm }),
                0x5 => Ok(Instruction::Lhu { rd, rs1, imm }),
                _ => Err(SimError::IllegalInstruction(insn)),
            }
        }

        // Store instructions - S-type
        0x23 => {
            let (funct3, rs1, rs2, imm) = extract_s_fields(insn);
            match funct3 {
                0x0 => Ok(Instruction::Sb { rs1, rs2, imm }),
                0x1 => Ok(Instruction::Sh { rs1, rs2, imm }),
                0x2 => Ok(Instruction::Sw { rs1, rs2, imm }),
                _ => Err(SimError::IllegalInstruction(insn)),
            }
        }

        // ALU Register-Immediate instructions - I-type
        0x13 => {
            let (rd, funct3, rs1, imm) = extract_i_fields(insn);
            match funct3 {
                0x0 => Ok(Instruction::Addi { rd, rs1, imm }),
                0x2 => Ok(Instruction::Slti { rd, rs1, imm }),
                0x3 => Ok(Instruction::Sltiu { rd, rs1, imm }),
                0x4 => Ok(Instruction::Xori { rd, rs1, imm }),
                0x6 => Ok(Instruction::Ori { rd, rs1, imm }),
                0x7 => Ok(Instruction::Andi { rd, rs1, imm }),
                0x1 => {
                    let shamt = (imm & 0x1F) as u8;
                    let shift_funct7 = ((imm >> 5) & 0x7F) as u8;
                    if shift_funct7 == 0x00 {
                        Ok(Instruction::Slli { rd, rs1, shamt })
                    } else {
                        Err(SimError::IllegalInstruction(insn))
                    }
                }
                0x5 => {
                    let shamt = (imm & 0x1F) as u8;
                    let shift_funct7 = ((imm >> 5) & 0x7F) as u8;
                    if shift_funct7 == 0x00 {
                        Ok(Instruction::Srli { rd, rs1, shamt })
                    } else if shift_funct7 == 0x20 {
                        Ok(Instruction::Srai { rd, rs1, shamt })
                    } else {
                        Err(SimError::IllegalInstruction(insn))
                    }
                }
                _ => Err(SimError::IllegalInstruction(insn)),
            }
        }

        // ALU Register-Register instructions - R-type
        0x33 => {
            let (rd, funct3, rs1, rs2, funct7) = extract_r_fields(insn);
            match funct3 {
                0x0 => match funct7 {
                    0x00 => Ok(Instruction::Add { rd, rs1, rs2 }),
                    0x20 => Ok(Instruction::Sub { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x1 => match funct7 {
                    0x00 => Ok(Instruction::Sll { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x2 => match funct7 {
                    0x00 => Ok(Instruction::Slt { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x3 => match funct7 {
                    0x00 => Ok(Instruction::Sltu { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x4 => match funct7 {
                    0x00 => Ok(Instruction::Xor { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x5 => match funct7 {
                    0x00 => Ok(Instruction::Srl { rd, rs1, rs2 }),
                    0x20 => Ok(Instruction::Sra { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x6 => match funct7 {
                    0x00 => Ok(Instruction::Or { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                0x7 => match funct7 {
                    0x00 => Ok(Instruction::And { rd, rs1, rs2 }),
                    _ => Err(SimError::IllegalInstruction(insn)),
                },
                _ => Err(SimError::IllegalInstruction(insn)),
            }
        }

        // FENCE (OP-FP or Misc-Mem)
        0x0F => {
            let (_, funct3, _, _) = extract_i_fields(insn);
            if funct3 == 0x0 {
                Ok(Instruction::Fence)
            } else {
                Err(SimError::IllegalInstruction(insn))
            }
        }

        // SYSTEM (ECALL, EBREAK)
        0x73 => {
            let (_, funct3, _, _) = extract_i_fields(insn);
            if funct3 == 0x0 {
                match insn {
                    0x00000073 => Ok(Instruction::Ecall),
                    0x00100073 => Ok(Instruction::Ebreak),
                    _ => Err(SimError::IllegalInstruction(insn)),
                }
            } else {
                Err(SimError::IllegalInstruction(insn))
            }
        }

        // Unsupported/illegal Opcode
        _ => Err(SimError::IllegalInstruction(insn)),
    }
}

// =========================================================================
// Comprehensive Binary Masking, Sign-Extension, and Decoding Unit Tests
// =========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_r_fields() {
        // add x5, x6, x7 (opcode=0x33, rd=5, funct3=0, rs1=6, rs2=7, funct7=0x00)
        // insn: 0000000 00111 00110 000 00101 0110011 -> 0x007302B3
        let insn = 0x007302B3;
        let (rd, funct3, rs1, rs2, funct7) = extract_r_fields(insn);
        assert_eq!(rd, 5);
        assert_eq!(funct3, 0);
        assert_eq!(rs1, 6);
        assert_eq!(rs2, 7);
        assert_eq!(funct7, 0x00);

        // sub x30, x31, x9 (opcode=0x33, rd=30, funct3=0, rs1=31, rs2=9, funct7=0x20)
        // insn: 0100000 01001 11111 000 11110 0110011 -> 0x409F8F33
        let insn2 = 0x409F8F33;
        let (rd, funct3, rs1, rs2, funct7) = extract_r_fields(insn2);
        assert_eq!(rd, 30);
        assert_eq!(funct3, 0);
        assert_eq!(rs1, 31);
        assert_eq!(rs2, 9);
        assert_eq!(funct7, 0x20);
    }

    #[test]
    fn test_extract_i_fields_positive() {
        // addi x2, x0, 5 (opcode=0x13, rd=2, funct3=0, rs1=0, imm=5)
        // insn: 000000000101 00000 000 00010 0010013 -> 0x00500113
        let insn = 0x00500113;
        let (rd, funct3, rs1, imm) = extract_i_fields(insn);
        assert_eq!(rd, 2);
        assert_eq!(funct3, 0);
        assert_eq!(rs1, 0);
        assert_eq!(imm, 5);
    }

    #[test]
    fn test_extract_i_fields_negative() {
        // addi x6, x5, -100 (opcode=0x13, rd=6, funct3=0, rs1=5, imm=-100)
        // -100 in 12-bit two's complement is 0xF9C (binary 111110011100)
        // insn: 111110011100 00101 000 00110 0010013 -> 0xF9C28313
        let insn = 0xF9C28313;
        let (rd, funct3, rs1, imm) = extract_i_fields(insn);
        assert_eq!(rd, 6);
        assert_eq!(funct3, 0);
        assert_eq!(rs1, 5);
        assert_eq!(imm, -100);
    }

    #[test]
    fn test_extract_s_fields_positive() {
        // sw x5, 12(x6) (opcode=0x23, funct3=2, rs1=6, rs2=5, imm=12)
        // imm = 12 (binary 000000001100): imm[11:5] = 0000000 (0x00), imm[4:0] = 01100 (12)
        // insn: 0b0000000_00101_00110_010_01100_0100011 -> 0x00532623
        let insn = 0x00532623;
        let (funct3, rs1, rs2, imm) = extract_s_fields(insn);
        assert_eq!(funct3, 2);
        assert_eq!(rs1, 6);
        assert_eq!(rs2, 5);
        assert_eq!(imm, 12);
    }

    #[test]
    fn test_extract_s_fields_negative() {
        // sw x5, -12(x6) (opcode=0x23, funct3=2, rs1=6, rs2=5, imm=-12)
        // -12 in 12-bit two's complement is 0xFF4 (binary 111111110100)
        // imm[11:5] = 1111111 (0x7F), imm[4:0] = 10100 (20 or 0x14)
        // insn: 1111111 00101 00110 010 10100 0100011 -> 0xFE532A23
        let insn = 0xFE532A23;
        let (funct3, rs1, rs2, imm) = extract_s_fields(insn);
        assert_eq!(funct3, 2);
        assert_eq!(rs1, 6);
        assert_eq!(rs2, 5);
        assert_eq!(imm, -12);
    }

    #[test]
    fn test_extract_b_fields_positive() {
        // beq x1, x2, 12 (opcode=0x63, funct3=0, rs1=1, rs2=2, imm=12)
        // imm = 12 (binary 0000000001100): imm[12]=0, imm[11]=0, imm[10:5]=000000, imm[4:1]=0110 (6)
        // insn: 0 000000 00010 00001 000 0110 0 1100011 -> 0x00208663
        let insn = 0x00208663;
        let (funct3, rs1, rs2, imm) = extract_b_fields(insn);
        assert_eq!(funct3, 0);
        assert_eq!(rs1, 1);
        assert_eq!(rs2, 2);
        assert_eq!(imm, 12);
    }

    #[test]
    fn test_extract_b_fields_negative() {
        // beq x1, x2, -16 (opcode=0x63, funct3=0, rs1=1, rs2=2, imm=-16)
        // -16 in 13-bit representation: 1_1111_1111_0000
        // imm[12]=1, imm[11]=1, imm[10:5]=111111 (0x3F), imm[4:1]=1000 (8)
        // insn: 1 111111 00010 00001 000 1000 1 1100011 -> 0xFE2088E3
        let insn = 0xFE2088E3;
        let (funct3, rs1, rs2, imm) = extract_b_fields(insn);
        assert_eq!(funct3, 0);
        assert_eq!(rs1, 1);
        assert_eq!(rs2, 2);
        assert_eq!(imm, -16);
    }

    #[test]
    fn test_extract_u_fields() {
        // lui x2, 0x12000 (opcode=0x37, rd=2, imm=0x12000000)
        // insn: 00010010000000000000 00010 0110111 -> 0x12000137
        let insn = 0x12000137;
        let (rd, imm) = extract_u_fields(insn);
        assert_eq!(rd, 2);
        assert_eq!(imm, 0x12000000);
    }

    #[test]
    fn test_extract_j_fields_positive() {
        // jal x1, 2048 (opcode=0x6F, rd=1, imm=2048)
        // imm = 2048 (binary 000001000000000000000):
        // imm[20]=0, imm[10:1]=0000000000, imm[11]=1, imm[19:12]=00000001
        // insn: 0 0000000000 1 00000001 00001 1101111 -> 0x001000EF
        let insn = 0x001000EF;
        let (rd, imm) = extract_j_fields(insn);
        assert_eq!(rd, 1);
        assert_eq!(imm, 2048);
    }

    #[test]
    fn test_extract_j_fields_negative() {
        // jal x0, -12 (opcode=0x6F, rd=0, imm=-12)
        // -12 in 21-bit two's complement: 1_1111_1111_1111_1111_0100
        // imm[20]=1, imm[10:1]=1111111010 (0x3FA), imm[11]=1, imm[19:12]=11111111 (0xFF)
        // insn: 1 1111111010 1 11111111 00000 1101111 -> 0xFF5FF06F
        let insn = 0xFF5FF06F;
        let (rd, imm) = extract_j_fields(insn);
        assert_eq!(rd, 0);
        assert_eq!(imm, -12);
    }

    // Previous instruction-specific decode tests to prevent regressions:

    #[test]
    fn test_decode_lui() {
        let insn = 0x00002137;
        let decoded = decode(insn).unwrap();
        assert_eq!(
            decoded,
            Instruction::Lui {
                rd: 2,
                imm: 0x00002000
            }
        );
    }

    #[test]
    fn test_decode_addi() {
        let insn = 0x00500113;
        let decoded = decode(insn).unwrap();
        assert_eq!(
            decoded,
            Instruction::Addi {
                rd: 2,
                rs1: 0,
                imm: 5
            }
        );
    }

    #[test]
    fn test_decode_branch_sign_extension() {
        let insn = 0xFE2088E3;
        let decoded = decode(insn).unwrap();
        assert_eq!(
            decoded,
            Instruction::Beq {
                rs1: 1,
                rs2: 2,
                imm: -16
            }
        );
    }

    #[test]
    fn test_decode_jal() {
        let decoded = decode(0xFF5FF06F).unwrap();
        assert_eq!(decoded, Instruction::Jal { rd: 0, imm: -12 });
    }

    #[test]
    fn test_decode_load_store() {
        let decoded_lw = decode(0x00832283).unwrap();
        assert_eq!(
            decoded_lw,
            Instruction::Lw {
                rd: 5,
                rs1: 6,
                imm: 8
            }
        );

        let decoded_sw = decode(0x00532623).unwrap();
        assert_eq!(
            decoded_sw,
            Instruction::Sw {
                rs1: 6,
                rs2: 5,
                imm: 12
            }
        );
    }

    #[test]
    fn test_decode_system() {
        assert_eq!(decode(0x00000073).unwrap(), Instruction::Ecall);
        assert_eq!(decode(0x00100073).unwrap(), Instruction::Ebreak);
    }

    #[test]
    fn test_decode_illegal() {
        assert_eq!(
            decode(0x00000000).unwrap_err(),
            SimError::IllegalInstruction(0x00000000)
        );
        assert_eq!(
            decode(0xFFFFFFFF).unwrap_err(),
            SimError::IllegalInstruction(0xFFFFFFFF)
        );
    }
}
