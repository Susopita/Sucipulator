/// Represents all RV32I base instruction variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    // Upper Immediates
    Lui { rd: u8, imm: u32 },
    Auipc { rd: u8, imm: u32 },

    // Jumps
    Jal { rd: u8, imm: i32 },
    Jalr { rd: u8, rs1: u8, imm: i32 },

    // Branches
    Beq { rs1: u8, rs2: u8, imm: i32 },
    Bne { rs1: u8, rs2: u8, imm: i32 },
    Blt { rs1: u8, rs2: u8, imm: i32 },
    Bge { rs1: u8, rs2: u8, imm: i32 },
    Bltu { rs1: u8, rs2: u8, imm: i32 },
    Bgeu { rs1: u8, rs2: u8, imm: i32 },

    // Loads
    Lb { rd: u8, rs1: u8, imm: i32 },
    Lh { rd: u8, rs1: u8, imm: i32 },
    Lw { rd: u8, rs1: u8, imm: i32 },
    Lbu { rd: u8, rs1: u8, imm: i32 },
    Lhu { rd: u8, rs1: u8, imm: i32 },

    // Stores
    Sb { rs1: u8, rs2: u8, imm: i32 },
    Sh { rs1: u8, rs2: u8, imm: i32 },
    Sw { rs1: u8, rs2: u8, imm: i32 },

    // Register-Immediate ALU Operations
    Addi { rd: u8, rs1: u8, imm: i32 },
    Slti { rd: u8, rs1: u8, imm: i32 },
    Sltiu { rd: u8, rs1: u8, imm: i32 },
    Xori { rd: u8, rs1: u8, imm: i32 },
    Ori { rd: u8, rs1: u8, imm: i32 },
    Andi { rd: u8, rs1: u8, imm: i32 },
    Slli { rd: u8, rs1: u8, shamt: u8 },
    Srli { rd: u8, rs1: u8, shamt: u8 },
    Srai { rd: u8, rs1: u8, shamt: u8 },

    // Register-Register ALU Operations
    Add { rd: u8, rs1: u8, rs2: u8 },
    Sub { rd: u8, rs1: u8, rs2: u8 },
    Sll { rd: u8, rs1: u8, rs2: u8 },
    Slt { rd: u8, rs1: u8, rs2: u8 },
    Sltu { rd: u8, rs1: u8, rs2: u8 },
    Xor { rd: u8, rs1: u8, rs2: u8 },
    Srl { rd: u8, rs1: u8, rs2: u8 },
    Sra { rd: u8, rs1: u8, rs2: u8 },
    Or { rd: u8, rs1: u8, rs2: u8 },
    And { rd: u8, rs1: u8, rs2: u8 },

    // System & Miscellaneous
    Fence,
    Ecall,
    Ebreak,
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Lui { rd, imm } => write!(f, "lui x{}, 0x{:x}", rd, imm),
            Instruction::Auipc { rd, imm } => write!(f, "auipc x{}, 0x{:x}", rd, imm),
            Instruction::Jal { rd, imm } => write!(f, "jal x{}, {}", rd, imm),
            Instruction::Jalr { rd, rs1, imm } => write!(f, "jalr x{}, x{}, {}", rd, rs1, imm),
            Instruction::Beq { rs1, rs2, imm } => write!(f, "beq x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Bne { rs1, rs2, imm } => write!(f, "bne x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Blt { rs1, rs2, imm } => write!(f, "blt x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Bge { rs1, rs2, imm } => write!(f, "bge x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Bltu { rs1, rs2, imm } => write!(f, "bltu x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Bgeu { rs1, rs2, imm } => write!(f, "bgeu x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Lb { rd, rs1, imm } => write!(f, "lb x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lh { rd, rs1, imm } => write!(f, "lh x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lw { rd, rs1, imm } => write!(f, "lw x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lbu { rd, rs1, imm } => write!(f, "lbu x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lhu { rd, rs1, imm } => write!(f, "lhu x{}, {}(x{})", rd, imm, rs1),
            Instruction::Sb { rs1, rs2, imm } => write!(f, "sb x{}, {}(x{})", rs2, imm, rs1),
            Instruction::Sh { rs1, rs2, imm } => write!(f, "sh x{}, {}(x{})", rs2, imm, rs1),
            Instruction::Sw { rs1, rs2, imm } => write!(f, "sw x{}, {}(x{})", rs2, imm, rs1),
            Instruction::Addi { rd, rs1, imm } => write!(f, "addi x{}, x{}, {}", rd, rs1, imm),
            Instruction::Slti { rd, rs1, imm } => write!(f, "slti x{}, x{}, {}", rd, rs1, imm),
            Instruction::Sltiu { rd, rs1, imm } => write!(f, "sltiu x{}, x{}, {}", rd, rs1, imm),
            Instruction::Xori { rd, rs1, imm } => write!(f, "xori x{}, x{}, {}", rd, rs1, imm),
            Instruction::Ori { rd, rs1, imm } => write!(f, "ori x{}, x{}, {}", rd, rs1, imm),
            Instruction::Andi { rd, rs1, imm } => write!(f, "andi x{}, x{}, {}", rd, rs1, imm),
            Instruction::Slli { rd, rs1, shamt } => write!(f, "slli x{}, x{}, {}", rd, rs1, shamt),
            Instruction::Srli { rd, rs1, shamt } => write!(f, "srli x{}, x{}, {}", rd, rs1, shamt),
            Instruction::Srai { rd, rs1, shamt } => write!(f, "srai x{}, x{}, {}", rd, rs1, shamt),
            Instruction::Add { rd, rs1, rs2 } => write!(f, "add x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Sub { rd, rs1, rs2 } => write!(f, "sub x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Sll { rd, rs1, rs2 } => write!(f, "sll x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Slt { rd, rs1, rs2 } => write!(f, "slt x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Sltu { rd, rs1, rs2 } => write!(f, "sltu x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Xor { rd, rs1, rs2 } => write!(f, "xor x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Srl { rd, rs1, rs2 } => write!(f, "srl x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Sra { rd, rs1, rs2 } => write!(f, "sra x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Or { rd, rs1, rs2 } => write!(f, "or x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::And { rd, rs1, rs2 } => write!(f, "and x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Fence => write!(f, "fence"),
            Instruction::Ecall => write!(f, "ecall"),
            Instruction::Ebreak => write!(f, "ebreak"),
        }
    }
}
