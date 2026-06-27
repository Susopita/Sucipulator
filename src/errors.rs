/// Represents standard RISC-V exceptions/traps and execution errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimError {
    /// PC is not aligned to instruction boundary (4 bytes in RV32I).
    InstructionAddressMisaligned(u32),
    /// Attempt to fetch an instruction from an invalid/out-of-bounds address.
    InstructionAccessFault(u32),
    /// The instruction word did not decode to a valid RV32I instruction.
    IllegalInstruction(u32),
    /// Encountered an `EBREAK` instruction.
    Breakpoint,
    /// Memory load address is misaligned for the read size.
    LoadAddressMisaligned(u32),
    /// Attempt to load from an invalid/out-of-bounds memory address.
    LoadAccessFault(u32),
    /// Memory store address is misaligned for the write size.
    StoreAddressMisaligned(u32),
    /// Attempt to store to an invalid/out-of-bounds memory address.
    StoreAccessFault(u32),
    /// Encountered an `ECALL` instruction (environment call from U/S/M-mode).
    EnvironmentCall,
}

impl std::fmt::Display for SimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SimError::InstructionAddressMisaligned(pc) => {
                write!(f, "Instruction Address Misaligned at PC: 0x{:08X}", pc)
            }
            SimError::InstructionAccessFault(pc) => {
                write!(f, "Instruction Access Fault at PC: 0x{:08X}", pc)
            }
            SimError::IllegalInstruction(insn) => {
                write!(f, "Illegal Instruction word: 0x{:08X}", insn)
            }
            SimError::Breakpoint => write!(f, "Breakpoint (EBREAK)"),
            SimError::LoadAddressMisaligned(addr) => {
                write!(f, "Load Address Misaligned at Address: 0x{:08X}", addr)
            }
            SimError::LoadAccessFault(addr) => {
                write!(f, "Load Access Fault at Address: 0x{:08X}", addr)
            }
            SimError::StoreAddressMisaligned(addr) => {
                write!(f, "Store Address Misaligned at Address: 0x{:08X}", addr)
            }
            SimError::StoreAccessFault(addr) => {
                write!(f, "Store Access Fault at Address: 0x{:08X}", addr)
            }
            SimError::EnvironmentCall => write!(f, "Environment Call (ECALL)"),
        }
    }
}

impl std::error::Error for SimError {}
