use crate::decoder;
use crate::errors::SimError;
use crate::instructions::Instruction;
use crate::memory::Memory;

/// Represents the ALU operation codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Sub,
    Sll,
    Slt,
    Sltu,
    Xor,
    Srl,
    Sra,
    Or,
    And,
}

/// The RV32I Central Processing Unit state.
pub struct Cpu {
    /// 32 general purpose registers.
    /// `regs[0]` corresponds to x0, which must remain immutable (always 0).
    regs: [u32; 32],
    /// The Program Counter.
    pub pc: u32,
}

impl Cpu {
    /// Creates a new CPU with all registers and Program Counter set to 0.
    pub fn new() -> Self {
        Self {
            regs: [0; 32],
            pc: 0,
        }
    }

    /// Creates a new CPU with a specific starting Program Counter.
    pub fn with_pc(pc: u32) -> Self {
        Self { regs: [0; 32], pc }
    }

    /// Read the value of a register.
    /// Enforces that x0 (index 0) always reads as 0.
    #[inline]
    pub fn read_reg(&self, index: u8) -> u32 {
        if index == 0 {
            0
        } else {
            self.regs[index as usize]
        }
    }

    /// Write a value to a register.
    /// Enforces that writes to x0 (index 0) are ignored.
    #[inline]
    pub fn write_reg(&mut self, index: u8, val: u32) {
        if index != 0 {
            self.regs[index as usize] = val;
        }
    }

    /// Evaluates a basic ALU operation on two 32-bit operands.
    fn eval_alu(&self, op: AluOp, op1: u32, op2: u32) -> u32 {
        match op {
            AluOp::Add => op1.wrapping_add(op2),
            AluOp::Sub => op1.wrapping_sub(op2),
            AluOp::Sll => op1 << (op2 & 0x1F),
            AluOp::Slt => {
                if (op1 as i32) < (op2 as i32) {
                    1
                } else {
                    0
                }
            }
            AluOp::Sltu => {
                if op1 < op2 {
                    1
                } else {
                    0
                }
            }
            AluOp::Xor => op1 ^ op2,
            AluOp::Srl => op1 >> (op2 & 0x1F),
            AluOp::Sra => ((op1 as i32) >> (op2 & 0x1F)) as u32,
            AluOp::Or => op1 | op2,
            AluOp::And => op1 & op2,
        }
    }

    /// Executes an ALU operation, writes the result to `rd`, and advances `pc` by 4.
    fn execute_alu(&mut self, rd: u8, op: AluOp, op1: u32, op2: u32) {
        let val = self.eval_alu(op, op1, op2);
        self.write_reg(rd, val);
        self.pc = self.pc.wrapping_add(4);
    }

    /// Safely updates the Program Counter after checking alignment constraints.
    /// If the target PC is not 4-byte aligned, returns an `InstructionAddressMisaligned` error
    /// and leaves the CPU PC pointing at the branch/jump instruction.
    fn update_pc(&mut self, target_pc: u32) -> Result<(), SimError> {
        if !target_pc.is_multiple_of(4) {
            Err(SimError::InstructionAddressMisaligned(target_pc))
        } else {
            self.pc = target_pc;
            Ok(())
        }
    }

    /// Fetches, decodes, and executes a single instruction.
    ///
    /// If successful, returns the instruction that was executed.
    /// If an exception occurs, returns a `SimError`.
    pub fn step(&mut self, mem: &mut impl Memory) -> Result<Instruction, SimError> {
        // RV32I instructions must be 4-byte aligned (pre-fetch check)
        if !self.pc.is_multiple_of(4) {
            return Err(SimError::InstructionAddressMisaligned(self.pc));
        }

        // Fetch raw instruction word from memory at PC
        let raw_insn = match mem.read_u32(self.pc) {
            Ok(insn) => insn,
            Err(SimError::LoadAccessFault(_)) => {
                return Err(SimError::InstructionAccessFault(self.pc));
            }
            Err(e) => return Err(e),
        };

        // Decode instruction
        let insn = decoder::decode(raw_insn)?;

        // Execute instruction
        self.execute(insn, mem)?;

        Ok(insn)
    }

    /// Executes a decoded instruction, updating CPU state (registers, PC) and/or memory.
    fn execute(&mut self, insn: Instruction, mem: &mut impl Memory) -> Result<(), SimError> {
        match insn {
            // LUI (Load Upper Immediate)
            Instruction::Lui { rd, imm } => {
                self.write_reg(rd, imm);
                self.pc = self.pc.wrapping_add(4);
            }

            // AUIPC (Add Upper Immediate to PC)
            Instruction::Auipc { rd, imm } => {
                let val = self.pc.wrapping_add(imm);
                self.write_reg(rd, val);
                self.pc = self.pc.wrapping_add(4);
            }

            // JAL (Jump and Link)
            Instruction::Jal { rd, imm } => {
                let next_pc = self.pc.wrapping_add(4);
                let target = self.pc.wrapping_add(imm as u32);
                self.update_pc(target)?;
                self.write_reg(rd, next_pc);
            }

            // JALR (Jump and Link Register)
            Instruction::Jalr { rd, rs1, imm } => {
                let base = self.read_reg(rs1);
                let target = (base.wrapping_add(imm as u32)) & !1;
                let next_pc = self.pc.wrapping_add(4);
                self.update_pc(target)?;
                self.write_reg(rd, next_pc);
            }

            // BEQ (Branch Equal)
            Instruction::Beq { rs1, rs2, imm } => {
                if self.read_reg(rs1) == self.read_reg(rs2) {
                    let target = self.pc.wrapping_add(imm as u32);
                    self.update_pc(target)?;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }

            // BNE (Branch Not Equal)
            Instruction::Bne { rs1, rs2, imm } => {
                if self.read_reg(rs1) != self.read_reg(rs2) {
                    let target = self.pc.wrapping_add(imm as u32);
                    self.update_pc(target)?;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }

            // BLT (Branch Less Than)
            Instruction::Blt { rs1, rs2, imm } => {
                let val1 = self.read_reg(rs1) as i32;
                let val2 = self.read_reg(rs2) as i32;
                if val1 < val2 {
                    let target = self.pc.wrapping_add(imm as u32);
                    self.update_pc(target)?;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }

            // BGE (Branch Greater than or Equal)
            Instruction::Bge { rs1, rs2, imm } => {
                let val1 = self.read_reg(rs1) as i32;
                let val2 = self.read_reg(rs2) as i32;
                if val1 >= val2 {
                    let target = self.pc.wrapping_add(imm as u32);
                    self.update_pc(target)?;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }

            // BLTU (Branch Less Than Unsigned)
            Instruction::Bltu { rs1, rs2, imm } => {
                if self.read_reg(rs1) < self.read_reg(rs2) {
                    let target = self.pc.wrapping_add(imm as u32);
                    self.update_pc(target)?;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }

            // BGEU (Branch Greater than or Equal Unsigned)
            Instruction::Bgeu { rs1, rs2, imm } => {
                if self.read_reg(rs1) >= self.read_reg(rs2) {
                    let target = self.pc.wrapping_add(imm as u32);
                    self.update_pc(target)?;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }

            // LB (Load Byte)
            Instruction::Lb { rd, rs1, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = mem.read_u8(addr)? as i8 as i32 as u32;
                self.write_reg(rd, val);
                self.pc = self.pc.wrapping_add(4);
            }

            // LH (Load Half-word)
            Instruction::Lh { rd, rs1, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = mem.read_u16(addr)? as i16 as i32 as u32;
                self.write_reg(rd, val);
                self.pc = self.pc.wrapping_add(4);
            }

            // LW (Load Word)
            Instruction::Lw { rd, rs1, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = mem.read_u32(addr)?;
                self.write_reg(rd, val);
                self.pc = self.pc.wrapping_add(4);
            }

            // LBU (Load Byte Unsigned)
            Instruction::Lbu { rd, rs1, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = mem.read_u8(addr)? as u32;
                self.write_reg(rd, val);
                self.pc = self.pc.wrapping_add(4);
            }

            // LHU (Load Half-word Unsigned)
            Instruction::Lhu { rd, rs1, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = mem.read_u16(addr)? as u32;
                self.write_reg(rd, val);
                self.pc = self.pc.wrapping_add(4);
            }

            // SB (Store Byte)
            Instruction::Sb { rs1, rs2, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = self.read_reg(rs2) as u8;
                mem.write_u8(addr, val)?;
                self.pc = self.pc.wrapping_add(4);
            }

            // SH (Store Half-word)
            Instruction::Sh { rs1, rs2, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = self.read_reg(rs2) as u16;
                mem.write_u16(addr, val)?;
                self.pc = self.pc.wrapping_add(4);
            }

            // SW (Store Word)
            Instruction::Sw { rs1, rs2, imm } => {
                let addr = self.read_reg(rs1).wrapping_add(imm as u32);
                let val = self.read_reg(rs2);
                mem.write_u32(addr, val)?;
                self.pc = self.pc.wrapping_add(4);
            }

            // Register-Immediate ALU Operations (re-routed through execute_alu)
            Instruction::Addi { rd, rs1, imm } => {
                self.execute_alu(rd, AluOp::Add, self.read_reg(rs1), imm as u32);
            }
            Instruction::Slti { rd, rs1, imm } => {
                self.execute_alu(rd, AluOp::Slt, self.read_reg(rs1), imm as u32);
            }
            Instruction::Sltiu { rd, rs1, imm } => {
                self.execute_alu(rd, AluOp::Sltu, self.read_reg(rs1), imm as u32);
            }
            Instruction::Xori { rd, rs1, imm } => {
                self.execute_alu(rd, AluOp::Xor, self.read_reg(rs1), imm as u32);
            }
            Instruction::Ori { rd, rs1, imm } => {
                self.execute_alu(rd, AluOp::Or, self.read_reg(rs1), imm as u32);
            }
            Instruction::Andi { rd, rs1, imm } => {
                self.execute_alu(rd, AluOp::And, self.read_reg(rs1), imm as u32);
            }
            Instruction::Slli { rd, rs1, shamt } => {
                self.execute_alu(rd, AluOp::Sll, self.read_reg(rs1), shamt as u32);
            }
            Instruction::Srli { rd, rs1, shamt } => {
                self.execute_alu(rd, AluOp::Srl, self.read_reg(rs1), shamt as u32);
            }
            Instruction::Srai { rd, rs1, shamt } => {
                self.execute_alu(rd, AluOp::Sra, self.read_reg(rs1), shamt as u32);
            }

            // Register-Register ALU Operations (re-routed through execute_alu)
            Instruction::Add { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Add, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Sub { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Sub, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Sll { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Sll, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Slt { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Slt, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Sltu { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Sltu, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Xor { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Xor, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Srl { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Srl, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Sra { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Sra, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::Or { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::Or, self.read_reg(rs1), self.read_reg(rs2));
            }
            Instruction::And { rd, rs1, rs2 } => {
                self.execute_alu(rd, AluOp::And, self.read_reg(rs1), self.read_reg(rs2));
            }

            // FENCE
            Instruction::Fence => {
                self.pc = self.pc.wrapping_add(4);
            }

            // ECALL
            Instruction::Ecall => {
                return Err(SimError::EnvironmentCall);
            }

            // EBREAK
            Instruction::Ebreak => {
                return Err(SimError::Breakpoint);
            }
        }
        Ok(())
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::FlatMemory;

    #[test]
    fn test_x0_immutability() {
        let mut cpu = Cpu::new();
        assert_eq!(cpu.read_reg(0), 0);

        // Try writing to x0
        cpu.write_reg(0, 100);
        assert_eq!(cpu.read_reg(0), 0);

        // Verify other register works
        cpu.write_reg(1, 100);
        assert_eq!(cpu.read_reg(1), 100);
    }

    #[test]
    fn test_step_addi_and_lui() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // 1. lui x5, 0x12000 -> 0x000122B7
        // 2. addi x6, x5, -100 -> 0xF9C28313
        let code = [
            0xB7, 0x22, 0x01, 0x00, // lui x5, 0x12000
            0x13, 0x83, 0xC2, 0xF9, // addi x6, x5, -100
        ];
        mem.load_binary(0, &code).unwrap();

        // Run first step (LUI)
        let insn1 = cpu.step(&mut mem).unwrap();
        assert!(matches!(
            insn1,
            Instruction::Lui {
                rd: 5,
                imm: 0x12000
            }
        ));
        assert_eq!(cpu.read_reg(5), 0x00012000);
        assert_eq!(cpu.pc, 4);

        // Run second step (ADDI)
        let insn2 = cpu.step(&mut mem).unwrap();
        assert!(matches!(
            insn2,
            Instruction::Addi {
                rd: 6,
                rs1: 5,
                imm: -100
            }
        ));
        // 0x12000 + (-100) = 0x12000 - 100 = 73728 - 100 = 73628 = 0x11F9C
        assert_eq!(cpu.read_reg(6), 0x11F9C);
        assert_eq!(cpu.pc, 8);
    }

    #[test]
    fn test_jal_and_jalr() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // jal x1, 16 -> 0x010000EF (at PC = 0, jumps to PC = 16)
        // At PC = 16: jalr x2, x1, -4 -> 0xFFC08167 (jumps to target = x1 + (-4) = 4 + (-4) = 0)
        let code = [
            0xEF, 0x00, 0x00, 0x01, // jal x1, 16
        ];
        mem.load_binary(0, &code).unwrap();

        let code_jalr = [
            0x67, 0x81, 0xC0, 0xFF, // jalr x2, x1, -4
        ];
        mem.load_binary(16, &code_jalr).unwrap();

        // Step JAL
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 16);
        assert_eq!(cpu.read_reg(1), 4); // Saved return address PC + 4

        // Step JALR
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 0); // Jumps back to 0
        assert_eq!(cpu.read_reg(2), 20); // Saved return address PC + 4 (16 + 4)
    }

    #[test]
    fn test_branching() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // beq x1, x2, 12 -> 0x00208663 (at PC = 0. x1 == x2 (both 0), so jumps to PC = 12)
        let code = [
            0x63, 0x86, 0x20, 0x00, // beq x1, x2, 12
        ];
        mem.load_binary(0, &code).unwrap();

        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 12);

        // Reset and test branch not taken
        cpu.pc = 0;
        cpu.write_reg(1, 100); // Now x1 != x2
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 4); // Not taken, simply advanced by 4
    }

    #[test]
    fn test_load_store() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // Store value: sw x5, 4(x6) -> 0x00532223 (at PC = 0. Store value of x5 at address x6 + 4)
        // Load value (signed): lb x7, 4(x6) -> 0x00430383 (at PC = 4. Load byte signed from address x6 + 4)
        // Load value (unsigned): lbu x8, 4(x6) -> 0x00434403 (at PC = 8)
        let code = [
            0x23, 0x22, 0x53, 0x00, // sw x5, 4(x6)
            0x83, 0x03, 0x43, 0x00, // lb x7, 4(x6)
            0x03, 0x44, 0x43, 0x00, // lbu x8, 4(x6)
        ];
        mem.load_binary(0, &code).unwrap();

        cpu.write_reg(5, 0xABCDFF90); // Word to store
        cpu.write_reg(6, 100); // Base address

        // Step SW
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 4);
        assert_eq!(mem.read_u32(104).unwrap(), 0xABCDFF90);

        // Step LB (loads 0x90 which is -112, sign-extends to 0xFFFFFF90)
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 8);
        assert_eq!(cpu.read_reg(7), 0xFFFFFF90);

        // Step LBU (loads 0x90 which is 144, zero-extends to 0x00000090)
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, 12);
        assert_eq!(cpu.read_reg(8), 0x00000090);
    }

    #[test]
    fn test_misaligned_pc() {
        let mut cpu = Cpu::with_pc(3);
        let mut mem = FlatMemory::new(1024);
        assert_eq!(
            cpu.step(&mut mem).unwrap_err(),
            SimError::InstructionAddressMisaligned(3)
        );
    }

    #[test]
    fn test_instruction_access_fault() {
        let mut cpu = Cpu::with_pc(2000); // Memory is only 1024 bytes
        let mut mem = FlatMemory::new(1024);
        assert_eq!(
            cpu.step(&mut mem).unwrap_err(),
            SimError::InstructionAccessFault(2000)
        );
    }
}

#[cfg(test)]
mod additional_proposed_tests {
    use crate::cpu::{AluOp, Cpu};
    use crate::errors::SimError;
    use crate::memory::FlatMemory;

    #[test]
    fn test_all_alu_ops() {
        let cpu = Cpu::default();

        // 1. ADD / SUB wrapping
        assert_eq!(cpu.eval_alu(AluOp::Add, 0xFFFF_FFFF, 1), 0);
        assert_eq!(cpu.eval_alu(AluOp::Sub, 0, 1), 0xFFFF_FFFF);

        // 2. SLL / SRL / SRA masking (rs2 lower 5 bits)
        assert_eq!(cpu.eval_alu(AluOp::Sll, 0x1, 33), 2); // 33 & 0x1F = 1, so 1 << 1 = 2
        assert_eq!(cpu.eval_alu(AluOp::Srl, 0x8000_0000, 33), 0x4000_0000); // shift by 1
        assert_eq!(cpu.eval_alu(AluOp::Sra, 0x8000_0000, 33), 0xC000_0000); // arithmetic shift by 1

        // 3. SLT / SLTU
        assert_eq!(cpu.eval_alu(AluOp::Slt, 0xFFFF_FFFF, 1), 1); // -1 < 1 is true (1)
        assert_eq!(cpu.eval_alu(AluOp::Sltu, 0xFFFF_FFFF, 1), 0); // 0xFFFF_FFFF < 1 is false (0)
        assert_eq!(cpu.eval_alu(AluOp::Slt, 1, 0xFFFF_FFFF), 0); // 1 < -1 is false (0)
        assert_eq!(cpu.eval_alu(AluOp::Sltu, 1, 0xFFFF_FFFF), 1); // 1 < 0xFFFF_FFFF is true (1)

        // 4. Logical XOR / OR / AND
        assert_eq!(cpu.eval_alu(AluOp::Xor, 0b1010, 0b1100), 0b0110);
        assert_eq!(cpu.eval_alu(AluOp::Or, 0b1010, 0b1100), 0b1110);
        assert_eq!(cpu.eval_alu(AluOp::And, 0b1010, 0b1100), 0b1000);
    }

    #[test]
    fn test_jump_alignment_fault_jal() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // JAL x1, 6 (imm = 6 is 2-byte aligned, but not 4-byte aligned).
        // Since PC starts at 0, target is 6.
        // x1 should NOT be modified because the exception is thrown before rd write is committed.
        // Opcode 0x6F: jal x1, 6
        // Immediate 6 representation in J-type:
        // imm[20] = 0, imm[10:1] = 0000000011 (3), imm[11] = 0, imm[19:12] = 00000000
        // instruction: 0_0000000011_0_00000000_00001_1101111 -> 0x006000EF
        let code = [0xEF, 0x00, 0x60, 0x00];
        mem.load_binary(0, &code).unwrap();

        cpu.write_reg(1, 0xDEADBEEF); // Initial value in rd

        let res = cpu.step(&mut mem);
        assert_eq!(res, Err(SimError::InstructionAddressMisaligned(6)));

        // Assert PC is still 0 (pointing at the faulting JAL instruction)
        assert_eq!(cpu.pc, 0);

        // Assert rd x1 was NOT written to and remains 0xDEADBEEF
        assert_eq!(cpu.read_reg(1), 0xDEADBEEF);
    }

    #[test]
    fn test_jump_alignment_fault_jalr() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // JALR x1, x2, 6.
        // Let x2 = 0. Target = (0 + 6) & !1 = 6. Misaligned (6 % 4 != 0).
        // Opcode 0x67: jalr x1, x2, 6 -> funct3 = 0, rd = 1, rs1 = 2, imm = 6
        // instruction: 000000000110_00010_000_00001_1100111 -> 0x006100E7
        let code = [0xE7, 0x00, 0x61, 0x00];
        mem.load_binary(0, &code).unwrap();

        cpu.write_reg(2, 0); // Base address = 0
        cpu.write_reg(1, 0xDEADBEEF); // Initial value in rd

        let res = cpu.step(&mut mem);
        assert_eq!(res, Err(SimError::InstructionAddressMisaligned(6)));
        assert_eq!(cpu.pc, 0);
        assert_eq!(cpu.read_reg(1), 0xDEADBEEF);
    }

    #[test]
    fn test_jalr_alignment_success_via_masking() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // JALR x1, x2, 5.
        // Let x2 = 0. Target = (0 + 5) & !1 = 4. Aligned (4 % 4 == 0).
        // Opcode 0x67: jalr x1, x2, 5 -> rd = 1, rs1 = 2, imm = 5
        // instruction: 000000000101_00010_000_00001_1100111 -> 0x005100E7
        let code = [0xE7, 0x00, 0x51, 0x00];
        mem.load_binary(0, &code).unwrap();

        cpu.write_reg(2, 0); // Base address = 0
        cpu.write_reg(1, 0xDEADBEEF); // Initial value in rd

        let res = cpu.step(&mut mem);
        assert!(res.is_ok());
        assert_eq!(cpu.pc, 4); // Successfully jumped to 4
        assert_eq!(cpu.read_reg(1), 4); // x1 got next PC (0 + 4 = 4)
    }

    #[test]
    fn test_branch_misaligned_taken() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // BEQ x1, x2, 6 (imm = 6).
        // Let x1 = 10, x2 = 10 (branch taken). Target = 6 (misaligned).
        // Opcode 0x63, funct3 = 0, rs1 = 1, rs2 = 2, imm = 6
        // imm = 6 (binary 0000000000110): imm[12]=0, imm[11]=0, imm[10:5]=000000, imm[4:1]=0011 (3)
        // instruction: 0 000000 00010 00001 000 0011 0 1100011 -> 0x00208363
        let code = [0x63, 0x83, 0x20, 0x00];
        mem.load_binary(0, &code).unwrap();

        cpu.write_reg(1, 10);
        cpu.write_reg(2, 10);

        let res = cpu.step(&mut mem);
        assert_eq!(res, Err(SimError::InstructionAddressMisaligned(6)));
        assert_eq!(cpu.pc, 0); // PC not updated
    }

    #[test]
    fn test_branch_misaligned_not_taken() {
        let mut cpu = Cpu::new();
        let mut mem = FlatMemory::new(1024);

        // BEQ x1, x2, 6 (imm = 6).
        // Let x1 = 10, x2 = 20 (branch not taken).
        // Target 6 is misaligned, but branch is NOT taken, so no exception should be raised.
        // PC should advance to 4.
        let code = [0x63, 0x83, 0x20, 0x00];
        mem.load_binary(0, &code).unwrap();

        cpu.write_reg(1, 10);
        cpu.write_reg(2, 20);

        let res = cpu.step(&mut mem);
        assert!(res.is_ok());
        assert_eq!(cpu.pc, 4); // Advanced to next instruction successfully
    }
}
