# Project: RV32I ALU & Control Flow Implementation Refactoring

## Architecture
- **CPU (`src/cpu.rs`)**: Maintains the CPU execution state: register file (`regs`), Program Counter (`pc`), and memory interface via the `Memory` trait. Handles fetching, decoding (delegated to `decoder`), and execution.
- **Decoder (`src/decoder.rs`)**: Decodes 32-bit instruction words into instruction AST/enum variants defined in `instructions.rs`.
- **Instructions (`src/instructions.rs`)**: Defines the enum representation (`Instruction`) of the RV32I instructions.

## Milestones
| # | Name | Scope | Dependencies | Status |
|---|------|-------|-------------|--------|
| M1 | Exploration | Inspect current code, confirm baseline tests pass, and formulate implementation design. | None | DONE |
| M2 | ALU Dispatch Refactoring | Refactor standard register-register and register-immediate ALU operations in `src/cpu.rs` into a unified `AluOp` dispatch table architecture. | M1 | PLANNED |
| M3 | Control Flow Improvements | Refactor PC updates for jumps/branches to execute target alignment checks immediately during instruction execution. Prevent register writes/PC changes on misaligned targets. | M2 | PLANNED |
| M4 | Test Suite Integration & Verification | Integrate proposed unit tests, check compilation, run test suite, and run Forensic Audit. | M3 | PLANNED |

## Interface Contracts
- **`Cpu::execute`**: Modifies internal CPU state (`regs`, `pc`) and interacts with memory. Must handle target alignment exceptions by raising `SimError::InstructionAddressMisaligned` before committing return addresses to target registers.
- **`SimError`**: Must correctly propagate errors from instruction address misalignment or fetch faults.
